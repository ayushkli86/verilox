// SPDX-License-Identifier: Apache-2.0
//! Signals that several modules use: which bits of one a module drives.

use std::collections::{BTreeMap, BTreeSet};

use verilox_elab::internal::{connected, joined, Range};
use verilox_elab::ir::{Expr, ExprKind, Process, ProcessKind, Stmt};
use verilox_elab::{Design, Direction, Instance, InstanceId, InstanceKind, SignalId};

use super::total_width;
use super::tristate::contents;

/// A flag for each bit of a signal.
pub(super) type Bits = Vec<bool>;

/// Bits from the first up to the second.
type Part = (u32, u32);

/// Most positions of a write at a run-time index that are told apart.
const MAX_PARTS: i64 = 1 << 10;

/// Sets in `bits` those set in `more`.
pub(super) fn add(bits: &mut Bits, more: &[bool]) {
    for (b, &m) in bits.iter_mut().zip(more) {
        *b |= m;
    }
}

/// No bits of a signal.
pub(super) fn none(design: &Design, sig: SignalId) -> Option<Bits> {
    let s = design[sig.instance()].signals.get(sig.index())?;
    Some(vec![false; total_width(s) as usize])
}

/// Whether an `initial` procedure of instance `id` gives a first value to a
/// signal that another instance drives, such as a register in it.
pub(super) fn starts_driven(design: &Design, id: InstanceId, p: &Process) -> bool {
    if p.kind != ProcessKind::Initial {
        return false;
    }
    let mut others = BTreeSet::new();
    assigned(&p.body, &design[id], &mut |sig: SignalId, _: Part| {
        if sig.instance() != id && design[sig.instance()].kind != InstanceKind::Interface {
            others.insert(sig);
        }
    });
    others.into_iter().any(|sig| {
        let at = contents(design, sig.instance());
        let signal = design[at].signals.get(sig.index());
        signal.is_some_and(|s| drives(design, at, &s.name))
    })
}

/// The bits an instance, without those below it, drives of the signals of
/// other instances.
pub(super) fn driven_outside(design: &Design, id: InstanceId) -> BTreeMap<SignalId, Bits> {
    let mut found: BTreeMap<SignalId, Bits> = BTreeMap::new();
    let mut note = |sig: SignalId, (low, high): Part| {
        if sig.instance() == id {
            return;
        }
        if !found.contains_key(&sig) {
            found.extend(none(design, sig).map(|bits| (sig, bits)));
        }
        if let Some(bits) = found.get_mut(&sig) {
            let end = bits.len().min(high as usize);
            bits[end.min(low as usize)..end].fill(true);
        }
    };
    let inst = &design[id];
    let processes = inst.processes.iter();
    let bodies = processes.filter(|p| !starts_driven(design, id, p));
    let bodies = bodies.map(|p| &p.body);
    for body in bodies.chain(inst.functions.iter().map(|f| &f.body)) {
        assigned(body, inst, &mut note);
    }
    for &c in &inst.children {
        let child = &design[c];
        for (conn, port, _) in connected(child) {
            let Some(e) = &conn.expr else { continue };
            if port.is_some_and(|p| matches!(p.direction, Direction::Out | Direction::InOut)) {
                driven(e, (0, e.width), &mut note);
            }
        }
    }
    found
}

/// The names of the signals of an instance in `side` of nets that are joined.
fn nets<'a>(inst: &'a Instance, side: &[Expr]) -> Vec<&'a str> {
    let mut found = Vec::new();
    for e in side {
        driven(e, (0, e.width), &mut |s: SignalId, _: Part| {
            let signal = inst.signals.get(s.index());
            found.extend(signal.map(|s| s.name.as_str()));
        });
    }
    found
}

/// Whether an instance or one below it drives its port `name`.
pub(super) fn drives(design: &Design, id: InstanceId, name: &str) -> bool {
    let id = contents(design, id);
    let inst = &design[id];
    // The nets that are one net with it.
    let mut names = vec![name];
    let mut at = 0;
    while let Some(&name) = names.get(at) {
        at += 1;
        for j in joined(inst) {
            let nets = j.sides.each_ref().map(|side| nets(inst, side));
            if let Some(own) = nets.iter().position(|side| side.contains(&name)) {
                let others = nets.iter().skip(1 - own).take(1).flatten();
                for other in others {
                    if !names.contains(other) {
                        names.push(other);
                    }
                }
            }
        }
    }
    drives_any(design, id, &names)
}

/// The same without the nets that are one net with it.
pub(super) fn drives_itself(design: &Design, id: InstanceId, name: &str) -> bool {
    drives_any(design, id, &[name])
}

fn drives_any(design: &Design, id: InstanceId, names: &[&str]) -> bool {
    let id = contents(design, id);
    let inst = &design[id];
    let mut found = false;
    let mut note = |sig: SignalId, _: Part| {
        let own = inst.signals.get(sig.index());
        found |= own.is_some_and(|s| sig.instance() == id && names.contains(&s.name.as_str()));
    };
    for p in &inst.processes {
        assigned(&p.body, inst, &mut note);
    }
    for &c in &inst.children {
        for (conn, port, _) in connected(&design[c]) {
            let out = port.is_some_and(|p| match p.direction {
                Direction::Out => true,
                Direction::InOut => drives(design, c, &conn.port),
                _ => false,
            });
            if let Some(e) = conn.expr.as_ref().filter(|_| out) {
                driven(e, (0, e.width), &mut note);
            }
        }
    }
    found
}

/// The bits of `width` at the positions `bias + stride * index`, or one range
/// around them when they are many or touch.
fn positions(index: &Expr, stride: i64, bias: i64, width: u32) -> Vec<Part> {
    let at = |i: i64| i128::from(bias) + i128::from(stride) * i128::from(i);
    let bits = |low: i128, high: i128| {
        let bit = |b: i128| b.clamp(0, u32::MAX.into()) as u32;
        (bit(low), bit(high + i128::from(width)))
    };
    let values = Range::of(index);
    let gaps = stride.unsigned_abs() > u64::from(width);
    if gaps && values.max.saturating_sub(values.min) < MAX_PARTS {
        let each = values.within(values.min, values.max);
        return each.map(|i| bits(at(i), at(i))).collect();
    }
    let (a, b) = (at(values.min), at(values.max));
    vec![bits(a.min(b), a.max(b))]
}

/// Notes the bits that an assignment to `part` of `e` drives.
fn driven(e: &Expr, part: Part, note: &mut impl FnMut(SignalId, Part)) {
    let shifted = |by: u32| (by.saturating_add(part.0), by.saturating_add(part.1));
    let start = |bias: i64| bias.saturating_add(part.0.into());
    let width = part.1.saturating_sub(part.0);
    match &e.kind {
        ExprKind::Signal { signal, lsb, .. } => note(*signal, shifted(*lsb)),
        ExprKind::Dynamic {
            signal,
            index,
            stride,
            bias,
            ..
        } => {
            for bits in positions(index, *stride, start(*bias), width) {
                note(*signal, bits);
            }
        }
        ExprKind::Slice { base, lsb, .. } => driven(base, shifted(*lsb), note),
        ExprKind::Select {
            base,
            index,
            stride,
            bias,
            ..
        } => {
            for (low, high) in positions(index, *stride, start(*bias), width) {
                if low < base.width {
                    driven(base, (low, high.min(base.width)), note);
                }
            }
        }
        ExprKind::Concat(parts) => parts.iter().for_each(|p| driven(p, (0, p.width), note)),
        _ => {}
    }
}

/// Notes the bits that a statement of `inst` drives.
fn assigned(s: &Stmt, inst: &Instance, note: &mut impl FnMut(SignalId, Part)) {
    match s {
        Stmt::Assign { lhs, .. } => lhs.iter().for_each(|e| driven(e, (0, e.width), note)),
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            assigned(then_branch, inst, note);
            if let Some(s) = else_branch {
                assigned(s, inst, note);
            }
        }
        Stmt::Case { items, default, .. } => {
            let bodies = items.iter().map(|i| &i.body);
            for s in bodies.chain(default.as_deref()) {
                assigned(s, inst, note);
            }
        }
        Stmt::Block(v) => v.iter().for_each(|s| assigned(s, inst, note)),
        Stmt::Loop { body, .. } => assigned(body, inst, note),
        Stmt::Call(name, args) => {
            let task = inst.functions.iter().find(|t| t.task && t.name == *name);
            let of_task = task.into_iter().flat_map(|t| t.args.iter().zip(args));
            for (_, e) in of_task.filter(|(a, _)| a.direction != Direction::In) {
                driven(e, (0, e.width), note);
            }
        }
        _ => {}
    }
}
