// SPDX-License-Identifier: Apache-2.0
//! Nets that are one net: a port that works in both directions and the net on
//! it (LRM 23.3.3.7), and those that a port expression, `tran` or `alias` joins.

use std::collections::{HashMap, HashSet, VecDeque};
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

/// What makes two nets one.
#[derive(Clone)]
enum Link {
    /// The port `name`, which is `signal` inside the instance.
    Port {
        name: Arc<str>,
        signal: SignalId,
    },
    Inside,
}

/// A net, here called the port, and the one it is connected to, which is
/// closer to the outermost net of all that are joined.
struct Joint {
    instance: InstanceId,
    link: Link,
    /// How many joints are between the net and the outermost one.
    level: u32,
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

impl Joint {
    fn driver(&self, signal: SignalId, (low, end): (u32, u32), value: NodeRef) -> Driver {
        let instance = self.instance;
        let origin = match &self.link {
            Link::Inside => Origin::Joined { instance },
            Link::Port { name, signal: own } => {
                let port = Arc::clone(name);
                match signal == *own {
                    true => Origin::PortIn { instance, port },
                    false => Origin::PortOut { instance, port },
                }
            }
        };
        Driver {
            signal,
            lsb: low,
            width: end - low,
            value,
            origin,
            kind: DriverKind::Comb,
            span: self.span,
        }
    }
}

fn joints(design: &Design, order: &[InstanceId]) -> Vec<Joint> {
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
                link: Link::Port {
                    name: Arc::clone(&c.port),
                    signal: port,
                },
                level: 0,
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
    }
    found
}

/// Bits of two signals that are one net.
struct Edge {
    instance: InstanceId,
    link: Link,
    span: Span,
    ends: [(SignalId, u32); 2],
    width: u32,
}

fn edges(design: &Design, order: &[InstanceId]) -> Vec<Edge> {
    let mut found = Vec::new();
    for j in joints(design, order) {
        for p in &j.parts {
            found.push(Edge {
                instance: j.instance,
                link: j.link.clone(),
                span: j.span,
                ends: [(p.signal, p.lsb), (j.port, p.at)],
                width: p.width.min(j.width.saturating_sub(p.at)),
            });
        }
    }
    for &instance in order {
        for j in joined(&design[instance]) {
            let mut sides = j.sides.iter().map(|side| {
                let mut nets = Vec::new();
                side.iter().for_each(|e| targets(e, &mut nets));
                nets
            });
            let (Some(mut a), Some(mut b)) = (sides.next(), sides.next()) else {
                continue;
            };
            // The parts at the end of both lists have the lowest bits left.
            while let (Some(x), Some(y)) = (a.last_mut(), b.last_mut()) {
                let width = x.2.min(y.2);
                found.push(Edge {
                    instance,
                    link: Link::Inside,
                    span: j.span,
                    ends: [(x.0, x.1), (y.0, y.1)],
                    width,
                });
                for part in [&mut *x, &mut *y] {
                    part.1 += width;
                    part.2 -= width;
                }
                let done = (x.2 == 0, y.2 == 0);
                if done.0 {
                    a.pop();
                }
                if done.1 {
                    b.pop();
                }
            }
        }
    }
    found
}

/// The joints of a design where nets inside the modules are joined too: ways
/// from the outermost bit of each net to its other bits, the first ones first.
fn ways(design: &Design, order: &[InstanceId]) -> Vec<Joint> {
    type Bit = (SignalId, u32);
    let edges = edges(design, order);
    let mut next: HashMap<Bit, Vec<(Bit, usize)>> = HashMap::new();
    for (at, e) in edges.iter().enumerate() {
        let [a, b] = e.ends;
        for k in 0..e.width {
            let (a, b) = ((a.0, a.1 + k), (b.0, b.1 + k));
            next.entry(a).or_default().push((b, at));
            next.entry(b).or_default().push((a, at));
        }
    }
    let depth = |id: InstanceId| std::iter::successors(design[id].parent, |&i| design[i].parent);
    let mut bits: Vec<(usize, bool, Bit)> = next
        .keys()
        .map(|&bit| {
            let inst = &design[bit.0.instance()];
            let name = inst.signals.get(bit.0.index()).map(|s| &s.name);
            let is_port = name.is_some_and(|n| inst.port(n).is_some());
            (depth(bit.0.instance()).count(), !is_port, bit)
        })
        .collect();
    bits.sort_unstable();
    let mut seen: HashSet<Bit> = HashSet::new();
    // (level, joint, net closer to the outermost one, net)
    let mut found: Vec<(u32, usize, Bit, Bit)> = Vec::new();
    for (_, _, first) in bits {
        if !seen.insert(first) {
            continue;
        }
        let mut open = VecDeque::from([(first, 1)]);
        while let Some((from, level)) = open.pop_front() {
            for &(to, edge) in next.get(&from).into_iter().flatten() {
                if seen.insert(to) {
                    found.push((level, edge, from, to));
                    open.push_back((to, level + 1));
                }
            }
        }
    }
    found.sort_unstable();
    let runs = found.chunk_by(|x, y| {
        let follows = |x: Bit, y: Bit| x.0 == y.0 && x.1 + 1 == y.1;
        (x.0, x.1) == (y.0, y.1) && follows(x.2, y.2) && follows(x.3, y.3)
    });
    let joint = |run: &[(u32, usize, Bit, Bit)]| {
        let &(level, edge, (signal, lsb), (port, base)) = run.first()?;
        let e = edges.get(edge)?;
        let width = run.len() as u32;
        let total = total_width(design, signal);
        Some(Joint {
            instance: e.instance,
            link: e.link.clone(),
            level,
            given: cut(signal_value(signal, total, total, false), lsb, width, total),
            span: e.span,
            port,
            base,
            width,
            total: total_width(design, port),
            parts: vec![Part {
                at: 0,
                signal,
                lsb,
                width,
            }],
            inside: Ranges::default(),
        })
    };
    runs.filter_map(joint).collect()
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
    let inside = order.iter().any(|&id| !joined(&design[id]).is_empty());
    let mut joints = match inside {
        true => ways(design, order),
        false => joints(design, order),
    };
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
    df.from_outside = df.drivers.len()..df.drivers.len();
    let mut several: HashMap<(SignalId, u32), Ranges> = HashMap::new();
    for j in &joints {
        let mut own = Ranges::default();
        for p in &j.parts {
            let others = several.entry((p.signal, j.level)).or_insert_with(|| {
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
    df.from_outside.end = df.drivers.len();
}
