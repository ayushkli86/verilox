// SPDX-License-Identifier: Apache-2.0
//! Ports that work in both directions: LRM 23.3.3.7 makes the port and the
//! net on it one net.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use verilox_elab::internal::{connected, joined};
use verilox_elab::{Design, Direction, InstanceId, InstanceKind, SignalId};
use verilox_span::Span;

use crate::cone::driven;
use crate::dataflow::{targets, total_width, Dataflow, Driver, DriverKind, Origin};
use crate::exec::{cut, port_value, signal_value};
use crate::node::{BySignal, NodeRef};
use crate::ranges::Ranges;

/// Bits of a signal that are connected to those of a port from `at` up.
struct Part {
    at: u32,
    signal: SignalId,
    lsb: u32,
    width: u32,
}

struct Joint<'a> {
    instance: InstanceId,
    name: Cow<'a, Arc<str>>,
    /// What the port gets from the net outside.
    given: NodeRef,
    span: Span,
    port: SignalId,
    /// The bits of the port that are connected.
    base: u32,
    width: u32,
    total: u32,
    parts: Vec<Part>,
    /// The bits that the module and those below it drive.
    inside: Ranges,
}

impl Joint<'_> {
    fn driver(&self, signal: SignalId, (low, end): (u32, u32), value: NodeRef) -> Driver {
        let (instance, port) = (self.instance, Arc::clone(&self.name));
        Driver {
            signal,
            lsb: low,
            width: end - low,
            value,
            origin: match signal == self.port {
                true => Origin::PortIn { instance, port },
                false => Origin::PortOut { instance, port },
            },
            kind: DriverKind::Comb,
            span: self.span,
        }
    }
}

fn joints<'a>(design: &'a Design, order: &[InstanceId]) -> Vec<Joint<'a>> {
    let mut found = Vec::new();
    for &id in order {
        let inst = &design[id];
        let both = |d: Direction| matches!(d, Direction::InOut | Direction::Ref);
        if inst.kind == InstanceKind::Blackbox || !inst.ports.iter().any(|p| both(p.direction)) {
            continue;
        }
        for (c, port, _) in connected(inst) {
            if !port.is_some_and(|p| both(p.direction)) {
                continue;
            }
            let index = inst.signals.iter().position(|s| *s.name == *c.port);
            let (Some(index), Some(expr)) = (index, &c.expr) else {
                continue;
            };
            let port = SignalId::new(id, index);
            let width = total_width(design, port);
            let mut signals = Vec::new();
            targets(expr, &mut signals);
            let mut at = 0u32;
            let mut parts = Vec::new();
            for (signal, lsb, width) in signals.into_iter().rev() {
                parts.push(Part {
                    at,
                    signal,
                    lsb,
                    width,
                });
                at = at.saturating_add(width);
            }
            found.push(Joint {
                instance: id,
                name: Cow::Borrowed(&c.port),
                given: port_value(design, inst.parent, expr, width),
                span: c.span,
                port,
                base: 0,
                width,
                total: width,
                parts,
                inside: Ranges::default(),
            });
        }
        // Inside, the port is the net outside and its nets are the ports.
        for j in joined(inst) {
            let Some(name) = inst.signals.get(j.port.index()).map(|s| &s.name) else {
                continue;
            };
            let name: Arc<str> = Arc::from(&**name);
            let outer = total_width(design, j.port);
            let mut nets = Vec::new();
            j.nets.iter().for_each(|e| targets(e, &mut nets));
            let mut at = 0u32;
            for (port, base, width) in nets.into_iter().rev() {
                let whole = signal_value(j.port, outer, outer, false);
                found.push(Joint {
                    instance: id,
                    name: Cow::Owned(Arc::clone(&name)),
                    given: cut(whole, at, width, outer),
                    span: j.span,
                    port,
                    base,
                    width,
                    total: total_width(design, port),
                    parts: vec![Part {
                        at: 0,
                        signal: j.port,
                        lsb: at,
                        width,
                    }],
                    inside: Ranges::default(),
                });
                at = at.saturating_add(width);
            }
        }
    }
    found
}

fn union(mut bits: Vec<(u32, u32)>) -> Ranges {
    bits.sort_unstable();
    let mut out = Ranges::default();
    bits.iter().for_each(|&(low, end)| out.add(low, end));
    out
}

/// The bits that more than one of the ranges has.
fn shared(mut bits: Vec<(u32, u32)>) -> Ranges {
    bits.sort_unstable();
    let mut out = Ranges::default();
    let mut reached = 0;
    for (low, end) in bits {
        out.add(low, end.min(reached));
        reached = reached.max(end);
    }
    out
}

/// Adds the drivers that connections of ports in both directions stand for:
/// what a module drives reaches the net outside, and what else drives that
/// net reaches the module.
pub(crate) fn connect(design: &Design, df: &mut Dataflow, order: &[InstanceId]) {
    let mut joints = joints(design, order);
    df.joints = df.drivers.len()..df.drivers.len();
    if joints.is_empty() {
        return;
    }
    let mut ends: BySignal<Vec<(u32, u32)>> = BySignal::default();
    for j in &joints {
        let nets = j.parts.iter().map(|p| p.signal);
        nets.chain([j.port]).for_each(|s| {
            ends.entry(s).or_default();
        });
    }
    for d in &df.drivers {
        if let Some(of) = ends.get_mut(&d.signal) {
            of.push(driven(d));
        }
    }
    // From the leaves up, what drives each port is known before its net.
    let mut out = Vec::new();
    for j in joints.iter_mut().rev() {
        let all = union(ends.get(&j.port).cloned().unwrap_or_default());
        for (low, end) in all.within(j.base, j.base.saturating_add(j.width)) {
            j.inside.add(low - j.base, end - j.base);
        }
        let value = signal_value(j.port, j.total, j.total, false);
        for p in j.parts.iter().rev() {
            let driven: Vec<_> = j
                .inside
                .within(p.at, p.at.saturating_add(p.width))
                .collect();
            for (low, end) in driven.into_iter().rev() {
                let to = |bit: u32| p.lsb.saturating_add(bit - p.at);
                let value = cut(value.clone(), j.base + low, end - low, j.total);
                let bits = (to(low), to(end));
                out.push(j.driver(p.signal, bits, value));
                ends.entry(p.signal).or_default().push(bits);
            }
        }
    }
    df.drivers.extend(out.into_iter().rev());
    let mut several: HashMap<SignalId, Ranges> = HashMap::new();
    for j in &joints {
        let mut own = Ranges::default();
        for p in &j.parts {
            let others = several.entry(p.signal).or_insert_with(|| {
                let all = ends.get(&p.signal).cloned();
                shared(all.unwrap_or_default())
            });
            for (low, end) in j.inside.within(p.at, p.at.saturating_add(p.width)) {
                let (from, to) = (low - p.at, end - p.at);
                let alone = others.missing(p.lsb.saturating_add(from), p.lsb.saturating_add(to));
                for (low, end) in alone {
                    own.add(low - p.lsb + p.at, end - p.lsb + p.at);
                }
            }
        }
        let connected = j.parts.last().map_or(j.width, |p| {
            let end = p.at.saturating_add(p.width);
            end.min(j.width)
        });
        let given = own.missing(0, connected);
        if given.is_empty() {
            continue;
        }
        for (low, end) in given {
            let value = cut(j.given.clone(), low, end - low, j.width);
            let (low, end) = (j.base + low, j.base + end);
            df.drivers.push(j.driver(j.port, (low, end), value));
            ends.entry(j.port).or_default().push((low, end));
        }
    }
    df.joints.end = df.drivers.len();
}
