// SPDX-License-Identifier: Apache-2.0
//! The modules of a design as nets and instances, and their Verilog.
//!
//! A module that only connects instances and nets is held as a structure.
//! One that computes something is held as text: it has its ports, and can be
//! instantiated.

use std::collections::HashMap;
use std::fmt;
use std::ops::Index;
use std::sync::Arc;

use verilox_const::Bit;
use verilox_diag::Diagnostic;
use verilox_elab::Direction;

use crate::Compiled;

mod build;
mod write;

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(u32);

        impl $name {
            fn new(index: usize) -> $name {
                $name(u32::try_from(index).unwrap_or(u32::MAX))
            }

            fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

id! {
    /// A module of a [`Netlist`].
    ModuleId
}
id! {
    /// A net of a [`Module`].
    NetId
}
id! {
    /// An instance in a [`Module`].
    InstanceId
}

/// Why a design has no netlist.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetlistError {
    /// The design has errors, which [`Compiled::diagnostics`] lists.
    Errors,
}

impl fmt::Display for NetlistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetlistError::Errors => write!(f, "the design has errors"),
        }
    }
}

impl std::error::Error for NetlistError {}

/// What one bit of a pin or an assignment is connected to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NetBit {
    /// A bit of a net, counted from its lowest one.
    Net(NetId, u32),
    /// A constant.
    Const(Bit),
    /// Nothing.
    Open,
}

/// An attribute: `(* keep = 1 *)`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Attribute {
    /// Name.
    pub name: String,
    /// Value as Verilog text, `None` for an attribute without one.
    pub value: Option<String>,
}

/// A parameter that an instance of a cell sets.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Parameter {
    /// Name; `$1` is the first one given by position.
    pub name: String,
    /// Value as Verilog text.
    pub value: String,
}

/// A net of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Net {
    /// Name, without the backslash of an escaped one.
    pub name: Arc<str>,
    /// Number of bits.
    pub width: u32,
    /// Declared range, `None` for a single bit declared without one.
    pub range: Option<(i64, i64)>,
    /// Whether the net is signed.
    pub signed: bool,
    /// Attributes of the declaration.
    pub attributes: Vec<Attribute>,
}

/// A port of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Port {
    /// Name.
    pub name: Arc<str>,
    /// Direction.
    pub direction: Direction,
    /// Number of bits; 0 for an interface port.
    pub width: u32,
    /// The net inside the module, `None` in a module held as text.
    pub net: Option<NetId>,
}

/// What an instance is an instance of.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cell {
    /// A module of the netlist.
    Module(ModuleId),
    /// A cell that the design does not define, by name.
    Undefined(Arc<str>),
}

/// An instance in a module.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Instance {
    /// Name, without the backslash of an escaped one.
    pub name: Arc<str>,
    /// What it is an instance of.
    pub cell: Cell,
    /// Parameters, for a cell that the design does not define. Those of a
    /// module are part of the module.
    pub parameters: Vec<Parameter>,
    /// Attributes of the instantiation.
    pub attributes: Vec<Attribute>,
    pins: Vec<PinEnd>,
    /// Those of all pins, the lowest bit of a pin first.
    bits: Vec<NetBit>,
}

/// A pin, and where its bits end in those of its instance.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PinEnd {
    name: Arc<str>,
    direction: Option<Direction>,
    end: u32,
}

/// A pin of an instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Pin<'a> {
    /// Name of the port, or its position from 0 for a cell that the design
    /// does not define and that is connected by position.
    pub name: &'a str,
    /// Direction, when the design defines the cell.
    pub direction: Option<Direction>,
    /// What each bit is connected to, the lowest first. Empty for an open pin
    /// of a cell that the design does not define.
    pub bits: &'a [NetBit],
}

impl Instance {
    /// The pins, in the order of the ports of a module.
    pub fn pins(&self) -> impl ExactSizeIterator<Item = Pin<'_>> {
        (0..self.pins.len()).map(|k| self.pin_at(k))
    }

    /// The pin named `name`.
    pub fn pin(&self, name: &str) -> Option<Pin<'_>> {
        let at = self.pins.iter().position(|p| *p.name == *name)?;
        Some(self.pin_at(at))
    }

    fn start(&self, pin: usize) -> usize {
        let before = pin.checked_sub(1).and_then(|k| self.pins.get(k));
        before.map_or(0, |p| p.end as usize)
    }

    fn pin_at(&self, k: usize) -> Pin<'_> {
        let pin = &self.pins[k];
        Pin {
            name: &pin.name,
            direction: pin.direction,
            bits: &self.bits[self.start(k)..pin.end as usize],
        }
    }
}

/// A continuous assignment between nets, the lowest bit of each side first.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Assign {
    /// Bits that are driven.
    pub target: Vec<NetBit>,
    /// What drives each of them.
    pub value: Vec<NetBit>,
}

/// A bit of a pin that is connected to a net.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Connection<'a> {
    /// The instance.
    pub instance: InstanceId,
    /// Name of the pin.
    pub pin: &'a str,
    /// Bit of the pin, counted from its lowest one.
    pub bit: u32,
    /// Bit of the net, counted from its lowest one.
    pub net_bit: u32,
}

/// A bit of an instance, by its position in [`Instance::bits`].
#[derive(Clone, Copy, Debug)]
struct Use {
    instance: InstanceId,
    at: u32,
}

/// A module of a netlist. Index it with a [`NetId`] or an [`InstanceId`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Module {
    /// Name, without the backslash of an escaped one.
    pub name: Arc<str>,
    /// Attributes of the definition.
    pub attributes: Vec<Attribute>,
    ports: Vec<Port>,
    nets: Vec<Net>,
    instances: Vec<Instance>,
    assigns: Vec<Assign>,
    uses: Vec<Vec<Use>>,
    net_names: HashMap<Arc<str>, NetId>,
    instance_names: HashMap<Arc<str>, InstanceId>,
    text: Option<String>,
}

impl Index<NetId> for Module {
    type Output = Net;

    fn index(&self, id: NetId) -> &Net {
        &self.nets[id.index()]
    }
}

impl Index<InstanceId> for Module {
    type Output = Instance;

    fn index(&self, id: InstanceId) -> &Instance {
        &self.instances[id.index()]
    }
}

impl Module {
    /// Whether the module is held as text, because it does more than connect
    /// instances and nets. It has no nets, instances and assignments here.
    pub fn is_text(&self) -> bool {
        self.text.is_some()
    }

    /// The ports in declaration order.
    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    /// The port named `name`.
    pub fn port(&self, name: &str) -> Option<&Port> {
        self.ports.iter().find(|p| *p.name == *name)
    }

    /// The nets, those of the ports among them, in declaration order.
    pub fn nets(&self) -> impl ExactSizeIterator<Item = (NetId, &Net)> {
        let nets = self.nets.iter().enumerate();
        nets.map(|(k, n)| (NetId::new(k), n))
    }

    /// The net named `name`.
    pub fn net(&self, name: &str) -> Option<NetId> {
        self.net_names.get(name).copied()
    }

    /// The instances in elaboration order.
    pub fn instances(&self) -> impl ExactSizeIterator<Item = (InstanceId, &Instance)> {
        let instances = self.instances.iter().enumerate();
        instances.map(|(k, i)| (InstanceId::new(k), i))
    }

    /// The instance named `name`.
    pub fn instance(&self, name: &str) -> Option<InstanceId> {
        self.instance_names.get(name).copied()
    }

    /// The assignments between nets.
    pub fn assigns(&self) -> &[Assign] {
        &self.assigns
    }

    /// The bits of pins that are connected to a net, by instance. Ports and
    /// assignments are not among them.
    pub fn connections(&self, net: NetId) -> impl Iterator<Item = Connection<'_>> {
        let uses = self.uses.get(net.index()).into_iter().flatten();
        uses.filter_map(|u| {
            let instance = self.instances.get(u.instance.index())?;
            let k = instance.pins.partition_point(|p| p.end <= u.at);
            let NetBit::Net(_, net_bit) = *instance.bits.get(u.at as usize)? else {
                return None;
            };
            Some(Connection {
                instance: u.instance,
                pin: &instance.pins.get(k)?.name,
                bit: u.at - instance.start(k) as u32,
                net_bit,
            })
        })
    }
}

/// The modules of a design, each held once for all its instances. Index it
/// with a [`ModuleId`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Netlist {
    modules: Vec<Module>,
    tops: Vec<ModuleId>,
    names: HashMap<Arc<str>, ModuleId>,
    /// Declarations outside the modules.
    shared: String,
    /// `E-EMIT-UNSUPPORTED` for each construct that the text of a module does
    /// not keep.
    pub diagnostics: Vec<Diagnostic>,
}

impl Index<ModuleId> for Netlist {
    type Output = Module;

    fn index(&self, id: ModuleId) -> &Module {
        &self.modules[id.index()]
    }
}

impl Netlist {
    /// The modules, those above first.
    pub fn modules(&self) -> impl ExactSizeIterator<Item = (ModuleId, &Module)> {
        let modules = self.modules.iter().enumerate();
        modules.map(|(k, m)| (ModuleId::new(k), m))
    }

    /// The module named `name`. A module used with several sets of parameters
    /// is one module for each, named as in
    /// [`emit_elaborated`](crate::codegen::emit_elaborated).
    pub fn module(&self, name: &str) -> Option<ModuleId> {
        self.names.get(name).copied()
    }

    /// The top modules.
    pub fn tops(&self) -> &[ModuleId] {
        &self.tops
    }

    /// The netlist as Verilog.
    pub fn verilog(&self) -> String {
        write::verilog(self)
    }
}

impl Compiled {
    /// The design as a [`Netlist`]. It is a copy: changes to it do not reach
    /// the design.
    pub fn netlist(&self) -> Result<Netlist, NetlistError> {
        match self.has_errors() {
            true => Err(NetlistError::Errors),
            false => Ok(build::netlist(&self.design, &self.library())),
        }
    }
}
