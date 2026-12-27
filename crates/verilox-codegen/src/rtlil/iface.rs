// SPDX-License-Identifier: Apache-2.0
use std::collections::{BTreeMap, HashMap};

use verilox_elab::internal::{interface_ports, interfaces_behind};
use verilox_elab::ir::{Expr, ExprKind, Process};
use verilox_elab::{Design, Instance, InstanceId, InstanceKind, SignalId};

use super::shared::{add, driven_outside, none, Bits};
use super::stmt_exprs;

/// A signal of the interface bound to an interface port, or of one inside it,
/// as a port of the module: `\b.data`.
#[derive(Clone)]
pub(super) struct IfacePort {
    at: Member,
    pub name: String,
    pub width: u32,
    /// The bits that the module or one below it drives.
    pub driven: Bits,
}

/// A signal by the path of its interface from an interface port on.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Member {
    path: String,
    index: usize,
}

/// The interface ports of each specialization. The module that instantiates
/// an interface holds its signals as wires and its processes; the modules it
/// is passed to read and drive those wires through ports.
#[derive(Default)]
pub(super) struct Ifaces {
    ports: HashMap<String, Vec<IfacePort>>,
}

impl IfacePort {
    /// The signal behind the port in an instance of the module, whose ports
    /// lead to the interfaces `behind`.
    pub fn signal(&self, behind: &HashMap<String, InstanceId>) -> Option<SignalId> {
        let interface = behind.get(&self.at.path)?;
        Some(SignalId::new(*interface, self.at.index))
    }
}

/// The interfaces instantiated in `id`, with those inside them. The ones
/// behind the interface ports of a top module are outside it.
pub(super) fn own_interfaces(design: &Design, id: InstanceId) -> Vec<InstanceId> {
    let ports = interface_ports(&design[id]);
    let inside = |id: InstanceId| {
        let children = design[id].children.iter().copied();
        children
            .filter(|&c| design[c].kind == InstanceKind::Interface)
            .filter(|&c| !ports.iter().any(|p| p.interface == c))
    };
    let mut out: Vec<InstanceId> = inside(id).collect();
    let mut next = 0;
    while let Some(&i) = out.get(next) {
        out.extend(inside(i));
        next += 1;
    }
    out
}

impl Ifaces {
    pub fn collect(
        design: &Design,
        names: &HashMap<InstanceId, String>,
        reps: &[InstanceId],
    ) -> Ifaces {
        let mut rep_of: HashMap<&str, InstanceId> = HashMap::new();
        for &r in reps {
            if let Some(n) = names.get(&r) {
                rep_of.insert(n, r);
            }
        }
        let mut out = Ifaces::default();
        for &r in reps {
            if let Some(n) = names.get(&r) {
                out.of_spec(design, names, &rep_of, n);
            }
        }
        out
    }

    pub fn ports(&self, spec: &str) -> &[IfacePort] {
        self.ports.get(spec).map_or(&[], Vec::as_slice)
    }

    fn of_spec(
        &mut self,
        design: &Design,
        names: &HashMap<InstanceId, String>,
        rep_of: &HashMap<&str, InstanceId>,
        spec: &str,
    ) -> Vec<IfacePort> {
        if let Some(p) = self.ports.get(spec) {
            return p.clone();
        }
        // A cycle cannot occur in an elaborated hierarchy; the empty entry
        // only guards against one.
        self.ports.insert(spec.to_string(), Vec::new());
        let Some(&rep) = rep_of.get(spec) else {
            return Vec::new();
        };
        let inst = &design[rep];
        let mut uses: BTreeMap<SignalId, Bits> = BTreeMap::new();
        let mut note = |sig: SignalId, driven: &[bool]| {
            if design[sig.instance()].kind != InstanceKind::Interface {
                return;
            }
            if !uses.contains_key(&sig) {
                uses.extend(none(design, sig).map(|bits| (sig, bits)));
            }
            if let Some(bits) = uses.get_mut(&sig) {
                add(bits, driven);
            }
        };
        // Every member of the modport is a port, as yosys-slang has it; with
        // no modport, every signal of the interface.
        for port in interface_ports(inst) {
            let iface = &design[port.interface];
            let named = port.modport.as_ref();
            let modport = named.and_then(|m| iface.modports.iter().find(|x| x.name == *m));
            for (k, s) in iface.signals.iter().enumerate() {
                if modport.is_none_or(|m| m.members.iter().any(|(n, _)| *n == s.name)) {
                    note(SignalId::new(port.interface, k), &[]);
                }
            }
        }
        for i in own_interfaces(design, rep).into_iter().chain([rep]) {
            reads(design, &design[i], &mut |sig| note(sig, &[]));
            for (sig, bits) in driven_outside(design, i) {
                note(sig, &bits);
            }
        }
        for &c in &inst.children {
            let child = &design[c];
            if matches!(child.kind, InstanceKind::Interface | InstanceKind::Blackbox) {
                continue;
            }
            let Some(cspec) = names.get(&c) else { continue };
            let behind = interfaces_behind(design, child).into_iter().collect();
            for ip in self.of_spec(design, names, rep_of, cspec) {
                if let Some(sig) = ip.signal(&behind) {
                    note(sig, &ip.driven);
                }
            }
        }
        let mut paths: HashMap<InstanceId, String> = HashMap::new();
        for (path, id) in interfaces_behind(design, inst) {
            paths.entry(id).or_insert(path);
        }
        let mut found: BTreeMap<Member, (String, Bits)> = BTreeMap::new();
        for (sig, driven) in uses {
            let signal = design[sig.instance()].signals.get(sig.index());
            if let (Some(path), Some(s)) = (paths.get(&sig.instance()), signal) {
                let (path, index) = (path.clone(), sig.index());
                let name = format!("{path}.{}", s.name);
                found.insert(Member { path, index }, (name, driven));
            }
        }
        let port = |(at, (name, driven)): (Member, (String, Bits))| IfacePort {
            at,
            name,
            width: driven.len() as u32,
            driven,
        };
        let ports: Vec<IfacePort> = found.into_iter().map(port).collect();
        self.ports.insert(spec.to_string(), ports.clone());
        ports
    }
}

/// Signals that the processes, functions and connections of `inst` name.
fn reads(design: &Design, inst: &Instance, note: &mut impl FnMut(SignalId)) {
    let mut read = |e: &Expr| {
        if let ExprKind::Signal { signal, .. } | ExprKind::Dynamic { signal, .. } = &e.kind {
            note(*signal);
        }
    };
    let events = inst.processes.iter().flat_map(|p: &Process| &p.events);
    events.for_each(|ev| ev.expr.visit(&mut read));
    let bodies = inst.processes.iter().map(|p| &p.body);
    for body in bodies.chain(inst.functions.iter().map(|f| &f.body)) {
        stmt_exprs(body, &mut read);
    }
    for &c in &inst.children {
        for e in design[c].connections.iter().filter_map(|c| c.expr.as_ref()) {
            e.visit(&mut read);
        }
    }
}
