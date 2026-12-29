// SPDX-License-Identifier: Apache-2.0
//! Edits of a netlist: what each does, what is refused, and random edits
//! undone one by one.

use std::collections::BTreeMap;

use verilox::elab::Direction;
use verilox::netlist::{Cell, EditError, Gate, InstanceId, ModuleId, NetBit, NetId, Netlist};
use verilox::value::Bit;
use verilox::{compile, Sources};

#[allow(clippy::unwrap_used)] // only tests call it
fn read(text: &str) -> Netlist {
    let mut sources = Sources::default();
    sources.texts.push(("top.sv".to_string(), text.to_string()));
    sources.blackbox_unknown = true;
    let compiled = compile(&sources).unwrap();
    assert!(!compiled.has_errors(), "{:?}\n{text}", compiled.diagnostics);
    compiled.netlist().unwrap()
}

fn cell_name(n: &Netlist, cell: &Cell) -> String {
    match cell {
        Cell::Module(id) => n[*id].name.to_string(),
        Cell::Undefined(name) => name.to_string(),
        Cell::Gate(gate) => gate.as_str().to_string(),
        _ => String::new(),
    }
}

/// What a netlist says, without the order of its nets and instances. Pins of
/// cells that are not defined count when they are connected.
fn outline(n: &Netlist) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for (_, m) in n.modules() {
        let bit = |b: &NetBit| match b {
            NetBit::Net(net, k) => format!("{}.{k}", m[*net].name),
            other => format!("{other:?}"),
        };
        let bits = |list: &[NetBit]| list.iter().map(bit).collect::<Vec<_>>().join(" ");
        let mut lines = Vec::new();
        for (_, i) in m.instances() {
            let mut pins: Vec<String> = i
                .pins()
                .filter(|p| !p.bits.is_empty())
                .map(|p| format!("{}={}", p.name, bits(p.bits)))
                .collect();
            pins.sort();
            let parameters = i
                .parameters
                .iter()
                .map(|p| format!("{}={}", p.name, p.value));
            let parameters: Vec<String> = parameters.collect();
            let cell = cell_name(n, &i.cell);
            lines.push(format!("{cell} #{parameters:?} {} {pins:?}", i.name));
        }
        lines.extend(m.nets().map(|(_, n)| format!("net {} {}", n.name, n.width)));
        for a in m.assigns() {
            lines.push(format!("assign {} = {}", bits(&a.target), bits(&a.value)));
        }
        lines.sort();
        for p in m.ports() {
            lines.push(format!("port {} {:?} {}", p.name, p.direction, p.width));
        }
        out.insert(m.name.to_string(), lines);
    }
    out
}

/// Every net knows the pins that are on it, and only those.
#[allow(clippy::unwrap_used)] // only tests call it
fn check(n: &Netlist) {
    for (id, m) in n.modules() {
        assert_eq!(n.module(&m.name), Some(id));
        let mut from_pins = Vec::new();
        for (id, i) in m.instances() {
            assert_eq!(m.instance(&i.name), Some(id));
            if let Cell::Module(cell) = i.cell {
                let pins: Vec<_> = i.pins().map(|p| (p.name, p.bits.len())).collect();
                let ports = n[cell].ports().iter();
                let ports: Vec<_> = ports.map(|p| (&*p.name, p.width as usize)).collect();
                assert_eq!(pins, ports, "{}", i.name);
            }
            for p in i.pins() {
                for (bit, b) in (0..).zip(p.bits) {
                    if let NetBit::Net(net, k) = *b {
                        assert!(m.nets().any(|(id, n)| id == net && k < n.width));
                        from_pins.push((net, id, p.name, bit, k));
                    }
                }
            }
        }
        let on = |net| {
            let connections = m.connections(net);
            connections.map(move |c| (net, c.instance, c.pin, c.bit, c.net_bit))
        };
        let mut from_nets: Vec<_> = m.nets().flat_map(|(net, _)| on(net)).collect();
        from_pins.sort();
        from_nets.sort();
        assert_eq!(from_pins, from_nets, "{}", m.name);
        assert!(m.nets().all(|(id, n)| m.net(&n.name) == Some(id)));
        for p in m.ports().iter().filter(|_| !m.is_text()) {
            assert_eq!(*m[p.net.unwrap()].name, *p.name);
        }
    }
}

const DESIGN: &str = "module top(input clk, input [3:0] a, output [3:0] y);
  wire [3:0] n;
  wire t;
  half u0 (.a(a[1:0]), .y(n[1:0]));
  half u1 (.a(a[3:2]), .y(n[3:2]));
  nand g (t, n[0], n[1], a[3]);
  BUF #(.SIZE(2)) b (.A(t), .Y(y[3]));
  DFF r (.C(clk), .D(n[2]), .Q(y[2]));
  assign y[1:0] = {n[3], 1'b0};
endmodule
module half(input [1:0] a, output [1:0] y);
  not (y[0], a[0]);
  buf (y[1], a[1]);
endmodule
module spare(input [1:0] a, output [1:0] y);
  assign y = a;
endmodule
";

#[test]
fn built_in_gates_are_instances() {
    let n = read(DESIGN);
    let top = &n[n.module("top").unwrap()];
    let g = &top[top.instance("g").unwrap()];
    assert_eq!(g.cell, Cell::Gate(Gate::Nand));
    let pins: Vec<_> = g.pins().map(|p| (p.name, p.direction)).collect();
    let (output, input) = (Some(Direction::Out), Some(Direction::In));
    assert_eq!(
        pins,
        [("0", output), ("1", input), ("2", input), ("3", input)]
    );
    let text = n.verilog();
    assert!(text.contains("  nand g(t, n[0], n[1], a[3]);\n"), "{text}");
    assert!(text.contains("  not gate_1(y[0], a[0]);\n"), "{text}");
    assert_eq!(outline(&read(&text)), outline(&n));
}

#[test]
fn gates_with_a_strength_or_a_delay_stay_text() {
    for gate in [
        "and #2 (y, a, b)",
        "and (strong0, weak1) (y, a, b)",
        "bufif1 (y, a, b)",
    ] {
        let n = read(&format!(
            "module top(input a, b, output y); {gate}; endmodule"
        ));
        assert!(n[n.tops()[0]].is_text(), "{gate}");
    }
}

#[test]
fn a_buffer_goes_between_a_cell_and_its_net() {
    let mut n = read(DESIGN);
    let top = n.module("top").unwrap();
    let r = n[top].instance("r").unwrap();
    let old = n[top][r].pin("D").unwrap().bits.to_vec();
    let net = n.add_net(top, "buffered", 1).unwrap();
    let buffer = n.add_instance(top, "BUF", "fix").unwrap();
    n.connect(top, buffer, "A", &old).unwrap();
    n.connect(top, buffer, "Y", &[NetBit::Net(net, 0)]).unwrap();
    n.connect(top, r, "D", &[NetBit::Net(net, 0)]).unwrap();
    n.set_parameter(top, buffer, "SIZE", Some("3")).unwrap();
    check(&n);
    let text = n.verilog();
    assert!(text.contains("  BUF #(.SIZE(3)) fix(\n    .A(n[2]),\n    .Y(buffered)\n  );\n"));
    assert!(text.contains("    .D(buffered),\n"), "{text}");
    assert_eq!(outline(&read(&text)), outline(&n));
}

#[test]
fn a_cell_is_swapped_for_one_with_the_same_ports() {
    let mut n = read(DESIGN);
    let top = n.module("top").unwrap();
    let find = |n: &Netlist, name| n[top].instance(name).unwrap();
    let (u, g, b) = (find(&n, "u0"), find(&n, "g"), find(&n, "b"));
    n.set_cell(top, u, "spare").unwrap();
    n.set_cell(top, g, "xor").unwrap();
    n.set_cell(top, b, "BUF_X4").unwrap();
    check(&n);
    let text = n.verilog();
    for line in [
        "  spare u0(\n    .a(a[1:0]),",
        "  xor g(t, n[0]",
        "  BUF_X4 #(.SIZE(2)) b(",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    let before = outline(&n);
    let refused = [
        (n.set_cell(top, u, "nand"), EditError::NoPort("a".into())),
        (n.set_cell(top, g, "not"), EditError::NoPort("1".into())),
        (
            n.set_cell(top, b, "spare"),
            EditError::Parameters("b".into()),
        ),
        (
            n.set_cell(top, find(&n, "r"), "half"),
            EditError::NoPort("C".into()),
        ),
        (
            n.set_cell(top, u, "top"),
            EditError::Recursive("top".into()),
        ),
    ];
    for (result, error) in refused {
        assert_eq!(result, Err(error));
    }
    assert_eq!(outline(&n), before);
}

#[test]
fn ports_change_in_every_instance() {
    let mut n = read(DESIGN);
    let (top, half) = (n.module("top").unwrap(), n.module("half").unwrap());
    n.rename_port(half, "a", "in").unwrap();
    n.add_port(half, "en", Direction::In, 1).unwrap();
    n.rename_module(half, "pair").unwrap();
    check(&n);
    let text = n.verilog();
    let u1 = "  pair u1(\n    .\\in (a[3:2]),\n    .y(n[3:2]),\n    .en()\n  );\n";
    let u1 = u1.replace("\\in ", "in");
    assert!(text.contains(&u1), "{text}");
    n.remove_port(half, "y").unwrap();
    check(&n);
    assert!(n[half].net("y").is_some());
    assert!(!n[top]
        .connections(n[top].net("n").unwrap())
        .any(|c| c.pin == "y"));
}

#[test]
fn a_netlist_is_made_from_nothing() {
    let mut n = Netlist::new();
    let inverter = n.add_module("inverter").unwrap();
    let a = n.add_port(inverter, "a", Direction::In, 1).unwrap();
    let y = n.add_port(inverter, "y", Direction::Out, 1).unwrap();
    let g = n.add_instance(inverter, "not", "g").unwrap();
    n.connect(inverter, g, "0", &[NetBit::Net(y, 0)]).unwrap();
    n.connect(inverter, g, "1", &[NetBit::Net(a, 0)]).unwrap();
    let top = n.add_module("top").unwrap();
    let u = n.add_instance(top, "inverter", "u").unwrap();
    n.connect(top, u, "a", &[NetBit::Const(Bit::One)]).unwrap();
    let w = n.add_port(top, "w", Direction::Out, 2).unwrap();
    n.connect(top, u, "y", &[NetBit::Net(w, 1)]).unwrap();
    n.add_assign(top, &[NetBit::Net(w, 0)], &[NetBit::Const(Bit::Zero)])
        .unwrap();
    check(&n);
    assert_eq!(n.tops(), [top]);
    let expected = "module inverter(
  input a,
  output y
);
  not g(y, a);
endmodule

module top(
  output [1:0] w
);
  assign w[0] = 1'b0;
  inverter u(
    .a(1'b1),
    .y(w[1])
  );
endmodule
";
    assert_eq!(n.verilog(), expected);
    assert_eq!(outline(&read(expected)), outline(&n));
}

#[test]
fn open_terminals_of_a_gate_get_a_wire_or_z() {
    let mut n = Netlist::new();
    let m = n.add_module("m").unwrap();
    n.add_instance(m, "buf", "g").unwrap();
    let text = n.verilog();
    assert!(
        text.contains("  wire [0:0] open_1;\n  buf g(open_1, 1'bz);\n"),
        "{text}"
    );
    read(&text);
}

#[test]
fn edits_that_break_a_rule_are_refused() {
    let mut n = read(DESIGN);
    let (top, half) = (n.module("top").unwrap(), n.module("half").unwrap());
    let net = |name| n[top].net(name).unwrap();
    let (t, bus, y) = (net("t"), net("n"), net("y"));
    let instance = |name| n[top].instance(name).unwrap();
    let (u, g, b) = (instance("u0"), instance("g"), instance("b"));
    let before = outline(&n);
    let one = NetBit::Const(Bit::One);
    let width = |expected, found| (expected, found);
    let taken = |name: &str| EditError::Taken(name.to_string());
    let invalid = |name: &str| EditError::InvalidName(name.to_string());
    let refused: Vec<(Result<(), EditError>, EditError)> = vec![
        (n.add_net(top, "t", 1).map(drop), taken("t")),
        (n.add_net(top, "u0", 1).map(drop), taken("u0")),
        (n.add_net(top, "a b", 1).map(drop), invalid("a b")),
        (n.add_net(top, "", 1).map(drop), invalid("")),
        (n.remove_net(top, t), EditError::InUse("t".into())),
        (n.remove_net(top, y), EditError::InUse("y".into())),
        (n.rename_net(top, y, "z"), EditError::InUse("y".into())),
        (n.rename_net(top, t, "g"), taken("g")),
        (n.rename_instance(top, g, "t"), taken("t")),
        (n.add_module("half").map(drop), taken("half")),
        (n.add_module("DFF").map(drop), taken("DFF")),
        (n.add_module("nand").map(drop), taken("nand")),
        (n.remove_module(half), EditError::InUse("half".into())),
        (
            n.add_instance(half, "top", "x").map(drop),
            EditError::Recursive("top".into()),
        ),
        (
            n.add_instance(top, "top", "x").map(drop),
            EditError::Recursive("top".into()),
        ),
        (
            n.connect(top, u, "b", &[one]),
            EditError::NoPort("b".into()),
        ),
        (n.connect(top, u, "y", &[one, one]), EditError::NotNet),
        (n.connect(top, g, "0", &[one]), EditError::NotNet),
        (
            n.connect(top, g, "5", &[one]),
            EditError::NoPort("5".into()),
        ),
        (
            n.connect(top, b, "A", &[NetBit::Net(bus, 4)]),
            EditError::Missing,
        ),
        (n.disconnect(top, b, "Z"), EditError::NoPort("Z".into())),
        (
            n.set_parameter(top, u, "W", Some("1")),
            EditError::Parameters("u0".into()),
        ),
        (n.add_assign(top, &[one], &[one]), EditError::NotNet),
        (n.remove_assign(top, 1), EditError::Missing),
        (n.rename_port(half, "a", "y"), taken("y")),
        (
            n.add_port(half, "a", Direction::In, 2).map(drop),
            taken("a"),
        ),
    ];
    for (k, (result, error)) in refused.into_iter().enumerate() {
        assert_eq!(result, Err(error), "{k}");
    }
    for (bits, (expected, found)) in [(vec![one], width(2, 1)), (vec![one; 3], width(2, 3))] {
        let error = n.connect(top, u, "a", &bits).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("{found} bits given for {expected}")
        );
    }
    for value in ["", "1)", "1), .q(2", "1 // x", "`X", "a;"] {
        let error = n.set_parameter(top, b, "SIZE", Some(value)).unwrap_err();
        assert_eq!(error, EditError::InvalidValue(value.into()), "{value}");
    }
    assert_eq!(outline(&n), before);
    check(&n);
}

#[test]
fn removed_things_stay_removed() {
    let mut n = read(DESIGN);
    let top = n.module("top").unwrap();
    let g = n[top].instance("g").unwrap();
    n.remove_instance(top, g).unwrap();
    assert_eq!(n.remove_instance(top, g), Err(EditError::Missing));
    assert_eq!(n.connect(top, g, "0", &[]), Err(EditError::Missing));
    assert_eq!(n[top].instance("g"), None);
    assert_eq!(&*n[top][g].name, "g");
    let spare = n.module("spare").unwrap();
    n.remove_module(spare).unwrap();
    assert_eq!(n.add_net(spare, "x", 1), Err(EditError::Missing));
    assert!(!n.verilog().contains("spare"));
    check(&n);
}

#[test]
fn what_text_names_keeps_its_name() {
    let mut n = read(
        "module top(input clk, output reg y, output z);
  sub u (.a(clk), .b());
  always @(posedge clk) y <= u.inner;
  other v (.a(clk), .z(z));
endmodule
module sub(input a, output b);
  wire inner, free;
  INV i (.A(a), .Y(inner));
endmodule
module other(input a, output z);
  assign z = a;
endmodule
",
    );
    let find = |name| n.module(name).unwrap();
    let (top, sub, other) = (find("top"), find("sub"), find("other"));
    let inner = n[sub].net("inner").unwrap();
    let free = n[sub].net("free").unwrap();
    let named = |name: &str| Err(EditError::NamedInText(name.to_string()));
    assert_eq!(n.rename_net(sub, inner, "x"), named("inner"));
    assert_eq!(n.rename_port(other, "a", "x"), named("a"));
    assert_eq!(n.remove_port(other, "a"), named("a"));
    assert_eq!(n.rename_module(other, "x"), named("other"));
    assert_eq!(
        n.remove_module(other),
        Err(EditError::InUse("other".into()))
    );
    assert_eq!(
        n.rename_module(top, "x"),
        Err(EditError::Text("top".into()))
    );
    assert_eq!(n.add_net(top, "x", 1), Err(EditError::Text("top".into())));
    n.rename_net(sub, free, "x").unwrap();
    n.add_port(other, "more", Direction::In, 1).unwrap();
    check(&n);
    read(&n.verilog());
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    fn pick<T: Clone>(&mut self, list: &[T]) -> Option<T> {
        let k = self.below(list.len());
        list.get(k).cloned()
    }
}

type Undo = Box<dyn Fn(&mut Netlist) -> Result<(), EditError>>;

/// A name for the undo, since an ID does not come back.
type Pins = Vec<(String, Vec<Option<(String, u32)>>, Vec<NetBit>)>;

fn pins(n: &Netlist, m: ModuleId, i: InstanceId) -> Pins {
    let name = |b: &NetBit| match b {
        NetBit::Net(net, k) => Some((n[m][*net].name.to_string(), *k)),
        _ => None,
    };
    let pins = n[m][i].pins();
    pins.map(|p| {
        (
            p.name.to_string(),
            p.bits.iter().map(name).collect(),
            p.bits.to_vec(),
        )
    })
    .collect()
}

fn restore(n: &mut Netlist, m: ModuleId, i: &str, old: &Pins) -> Result<(), EditError> {
    let id = n[m].instance(i).ok_or(EditError::Missing)?;
    for (pin, names, bits) in old {
        let mut now = Vec::new();
        for (name, bit) in names.iter().zip(bits) {
            now.push(match name {
                Some((net, k)) => NetBit::Net(n[m].net(net).ok_or(EditError::Missing)?, *k),
                None => *bit,
            });
        }
        n.connect(m, id, pin, &now)?;
    }
    Ok(())
}

fn some_bits(n: &Netlist, m: ModuleId, count: usize, r: &mut Random) -> Vec<NetBit> {
    let nets: Vec<(NetId, u32)> = n[m].nets().map(|(id, net)| (id, net.width)).collect();
    let bit = |r: &mut Random| match (r.below(8), r.pick(&nets)) {
        (0, _) | (_, None) => NetBit::Const([Bit::Zero, Bit::One][r.below(2)]),
        (1, _) => NetBit::Open,
        (_, Some((net, width))) => NetBit::Net(net, r.below(width as usize) as u32),
    };
    (0..count).map(|_| bit(r)).collect()
}

/// One random edit and the edit that takes it back, or why it was refused.
#[allow(clippy::unwrap_used)] // only tests call it
fn edit(n: &mut Netlist, step: usize, r: &mut Random) -> Result<Undo, EditError> {
    let modules: Vec<ModuleId> = n.modules().map(|(id, _)| id).collect();
    let m = r.pick(&modules).unwrap();
    let nets: Vec<NetId> = n[m].nets().map(|(id, _)| id).collect();
    let instances: Vec<InstanceId> = n[m].instances().map(|(id, _)| id).collect();
    let fresh = format!("x{step}");
    let cells = [
        "half", "spare", "top", "nand", "buf", "BUF", "DFF", "xor", "not",
    ];
    match r.below(13) {
        0 => {
            n.add_net(m, &fresh, 1 + r.below(4) as u32)?;
            Ok(Box::new(move |n| {
                let id = n[m].net(&fresh).ok_or(EditError::Missing)?;
                n.remove_net(m, id)
            }))
        }
        1 => {
            let id = r.pick(&nets).ok_or(EditError::Missing)?;
            let (old, width) = (n[m][id].name.to_string(), n[m][id].width);
            n.remove_net(m, id)?;
            Ok(Box::new(move |n| n.add_net(m, &old, width).map(drop)))
        }
        2 => {
            let id = r.pick(&nets).ok_or(EditError::Missing)?;
            let old = n[m][id].name.to_string();
            n.rename_net(m, id, &fresh)?;
            Ok(Box::new(move |n| {
                let id = n[m].net(&fresh).ok_or(EditError::Missing)?;
                n.rename_net(m, id, &old)
            }))
        }
        3 => {
            n.add_instance(m, r.pick(&cells).unwrap(), &fresh)?;
            Ok(Box::new(move |n| {
                let id = n[m].instance(&fresh).ok_or(EditError::Missing)?;
                n.remove_instance(m, id)
            }))
        }
        4 => {
            let id = r.pick(&instances).ok_or(EditError::Missing)?;
            let (name, old) = (n[m][id].name.to_string(), pins(n, m, id));
            let cell = cell_name(n, &n[m][id].cell);
            let parameters = n[m][id].parameters.clone();
            n.remove_instance(m, id)?;
            Ok(Box::new(move |n| {
                let id = n.add_instance(m, &cell, &name)?;
                for p in &parameters {
                    n.set_parameter(m, id, &p.name, Some(&p.value))?;
                }
                restore(n, m, &name, &old)
            }))
        }
        5 => {
            let id = r.pick(&instances).ok_or(EditError::Missing)?;
            let old = n[m][id].name.to_string();
            n.rename_instance(m, id, &fresh)?;
            Ok(Box::new(move |n| {
                let id = n[m].instance(&fresh).ok_or(EditError::Missing)?;
                n.rename_instance(m, id, &old)
            }))
        }
        6..=8 => {
            let id = r.pick(&instances).ok_or(EditError::Missing)?;
            let (name, old) = (n[m][id].name.to_string(), pins(n, m, id));
            let (pin, _, bits) = r.pick(&old).ok_or(EditError::Missing)?;
            let bits = some_bits(n, m, bits.len(), r);
            n.connect(m, id, &pin, &bits)?;
            Ok(Box::new(move |n| restore(n, m, &name, &old)))
        }
        9 => {
            let id = r.pick(&instances).ok_or(EditError::Missing)?;
            let name = n[m][id].name.to_string();
            let (cell, old) = (cell_name(n, &n[m][id].cell), pins(n, m, id));
            n.set_cell(m, id, r.pick(&cells).unwrap())?;
            Ok(Box::new(move |n| {
                let id = n[m].instance(&name).ok_or(EditError::Missing)?;
                n.set_cell(m, id, &cell)?;
                restore(n, m, &name, &old)
            }))
        }
        10 => {
            let direction = [Direction::In, Direction::Out, Direction::InOut][r.below(3)];
            n.add_port(m, &fresh, direction, 1 + r.below(3) as u32)?;
            Ok(Box::new(move |n| {
                n.remove_port(m, &fresh)?;
                let id = n[m].net(&fresh).ok_or(EditError::Missing)?;
                n.remove_net(m, id)
            }))
        }
        11 => {
            let ports: Vec<String> = n[m].ports().iter().map(|p| p.name.to_string()).collect();
            let old = r.pick(&ports).ok_or(EditError::Missing)?;
            n.rename_port(m, &old, &fresh)?;
            Ok(Box::new(move |n| n.rename_port(m, &fresh, &old)))
        }
        _ => {
            let count = 1 + r.below(3);
            let (target, value) = (some_bits(n, m, count, r), some_bits(n, m, count, r));
            n.add_assign(m, &target, &value)?;
            Ok(Box::new(move |n| {
                let last = n[m].assigns().len().checked_sub(1);
                n.remove_assign(m, last.ok_or(EditError::Missing)?)
            }))
        }
    }
}

#[test]
fn random_edits_can_be_taken_back() {
    let (mut done, mut refused) = (0, 0);
    for seed in 1..=60 {
        let mut r = Random(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
        let mut n = read(DESIGN);
        let mut history = vec![outline(&n)];
        let mut undo = Vec::new();
        for step in 0..60 {
            match edit(&mut n, step, &mut r) {
                Ok(back) => {
                    undo.push(back);
                    history.push(outline(&n));
                    done += 1;
                }
                Err(_) => {
                    assert_eq!(
                        Some(&outline(&n)),
                        history.last(),
                        "seed {seed} step {step}"
                    );
                    refused += 1;
                }
            }
            check(&n);
        }
        let written = read(&n.verilog());
        check(&written);
        for (step, back) in undo.iter().enumerate().rev() {
            assert_eq!(
                Some(&outline(&n)),
                history.get(step + 1),
                "seed {seed} step {step}"
            );
            assert_eq!(back(&mut n), Ok(()), "seed {seed} step {step}");
            check(&n);
        }
        assert_eq!(Some(&outline(&n)), history.first(), "seed {seed}");
    }
    assert!(done > 1500, "{done} edits, {refused} refused");
}
