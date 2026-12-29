// SPDX-License-Identifier: Apache-2.0
//! The Verilog of a netlist is the design it was made from.

use std::collections::BTreeSet;

use verilox::analysis::SignalBits;
use verilox::elab::SignalId;
use verilox::netlist::{Cell, Module, NetBit, Netlist};
use verilox::{compile, Compiled, Sources};
use verilox_testkit::{discover, Fixture, Stage};

#[allow(clippy::unwrap_used)] // only tests call it
fn read(name: &str, text: &str, fx: &Fixture) -> Compiled {
    let mut sources = Sources::default();
    sources.texts.push((name.to_string(), text.to_string()));
    sources.tops = fx.directives.top.clone().into_iter().collect();
    sources.blackbox_unknown = fx.directives.blackbox;
    compile(&sources).unwrap()
}

/// What each bit of each signal depends on, by path and bit.
fn dataflow(c: &Compiled) -> Vec<String> {
    let df = c.dataflow();
    let mut out = Vec::new();
    for (id, inst) in c.design.instances() {
        for (k, s) in inst.signals.iter().enumerate() {
            let signal = SignalId::new(id, k);
            for bit in 0..s.ty.width().min(64) {
                let cone = df.fan_in_bits(SignalBits::new(signal, bit, 1), &BTreeSet::new());
                let mut ends = Vec::new();
                for b in &cone.bits {
                    let inst = &c.design[b.signal.instance()];
                    let name = &inst.signals[b.signal.index()].name;
                    ends.push(format!("{}.{name} {}+{}", inst.path, b.lsb, b.width));
                }
                ends.sort();
                out.push(format!(
                    "{}.{} {bit}: {}",
                    inst.path,
                    s.name,
                    ends.join(", ")
                ));
            }
        }
    }
    out.sort();
    out
}

fn errors(c: &Compiled) -> Vec<String> {
    let errors = c.diagnostics.iter();
    let errors = errors.filter(|d| d.severity() == verilox::diag::Severity::Error);
    errors.map(|d| d.render(&c.db)).collect()
}

/// Every connection is listed by its net, and nothing else is.
#[allow(clippy::unwrap_used)] // only tests call it
fn check_connections(n: &Netlist, m: &Module) {
    let mut from_pins = Vec::new();
    for (id, i) in m.instances() {
        assert_eq!(m.instance(&i.name), Some(id));
        for p in i.pins() {
            if let Cell::Module(cell) = i.cell {
                let port = n[cell].port(p.name).unwrap();
                assert_eq!(port.width as usize, p.bits.len(), "{}.{}", i.name, p.name);
                assert_eq!(Some(port.direction), p.direction);
            }
            for (bit, b) in (0..).zip(p.bits) {
                if let NetBit::Net(net, net_bit) = *b {
                    assert!(net_bit < m[net].width);
                    from_pins.push((net, id, p.name, bit, net_bit));
                }
            }
        }
    }
    let mut from_nets = Vec::new();
    for (net, n) in m.nets() {
        assert_eq!(m.net(&n.name), Some(net));
        let connections = m.connections(net);
        from_nets.extend(connections.map(|c| (net, c.instance, c.pin, c.bit, c.net_bit)));
    }
    from_pins.sort();
    from_nets.sort();
    assert_eq!(from_pins, from_nets);
}

#[test]
fn fixtures_come_back_the_same() {
    let mut problems = Vec::new();
    let (mut structures, mut texts) = (0, 0);
    for stage in [Stage::Codegen, Stage::Elab, Stage::Dataflow] {
        let (fixtures, errors_found) = discover(stage);
        assert!(errors_found.is_empty(), "{errors_found:?}");
        for fx in &fixtures {
            let first = read(&fx.name, &fx.source, fx);
            let Ok(n) = first.netlist() else { continue };
            for (_, m) in n.modules() {
                check_connections(&n, m);
                match m.is_text() {
                    true => texts += 1,
                    false => structures += 1,
                }
            }
            if !n.diagnostics.is_empty() || n.modules().all(|(_, m)| m.is_text()) {
                continue;
            }
            let text = n.verilog();
            let again = read("netlist.sv", &text, fx);
            let found = errors(&again);
            if !found.is_empty() {
                problems.push(format!("{}: {}\n{text}", fx.name, found.join("; ")));
                continue;
            }
            let (a, b) = (dataflow(&first), dataflow(&again));
            for (a, b) in a.iter().zip(&b).filter(|(a, b)| a != b) {
                problems.push(format!("{}:\n- {a}\n+ {b}", fx.name));
            }
            if a.len() != b.len() {
                problems.push(format!("{}: {} bits, then {}", fx.name, a.len(), b.len()));
            }
            // Where a module stays text, its text is written again.
            if n.modules().all(|(_, m)| !m.is_text()) {
                let twice = again.netlist().unwrap().verilog();
                if twice != text {
                    problems.push(format!("{}: written\n{text}\nthen\n{twice}", fx.name));
                }
            }
        }
    }
    println!("{structures} modules as structures, {texts} as text");
    assert!(
        problems.is_empty(),
        "{} differ\n{}",
        problems.len(),
        problems.join("\n\n")
    );
}
