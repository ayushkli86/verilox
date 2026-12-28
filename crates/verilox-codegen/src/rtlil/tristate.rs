// SPDX-License-Identifier: Apache-2.0
//! Which drivers of a net can be z, so that others may drive it too.

use std::collections::{HashMap, HashSet};

use verilox_const::Bit;
use verilox_elab::internal::joined;
use verilox_elab::ir::{Expr, ExprKind, Stmt};
use verilox_elab::{Design, Direction, InstanceId, SignalId};

/// What a signal gets unchanged: z, and the values of other signals.
#[derive(Default)]
struct Passed {
    z: bool,
    from: Vec<SignalId>,
}

impl Passed {
    /// Adds what a value is made of. Operators turn z into x (LRM 11.4).
    fn add(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Const(v) => self.z |= (0..v.width()).any(|i| v.get(i) == Bit::Z),
            ExprKind::Signal { signal, .. } | ExprKind::Dynamic { signal, .. } => {
                self.from.push(*signal);
            }
            ExprKind::Slice { base: e, .. }
            | ExprKind::Select { base: e, .. }
            | ExprKind::Replicate(_, e) => self.add(e),
            ExprKind::Cond(_, a, b) => {
                self.add(a);
                self.add(b);
            }
            ExprKind::Concat(parts) => parts.iter().for_each(|e| self.add(e)),
            _ => {}
        }
    }
}

/// What the drivers in each instance pass on, found when it is asked for.
#[derive(Default)]
pub(super) struct Releases {
    known: HashMap<InstanceId, HashMap<SignalId, Passed>>,
}

impl Releases {
    fn of(&mut self, design: &Design, id: InstanceId, signal: SignalId) -> Option<&Passed> {
        let at = contents(design, id);
        let found = self.known.entry(at).or_insert_with(|| passed(design, at));
        match signal.instance() == id {
            true => found.get(&SignalId::new(at, signal.index())),
            false => found.get(&signal),
        }
    }

    /// Whether what one of the instances drives of a signal can be z.
    pub fn can_be_z(
        &mut self,
        design: &Design,
        instances: impl IntoIterator<Item = InstanceId>,
        signal: SignalId,
    ) -> bool {
        let mut seen = HashSet::from([signal]);
        let mut todo = Vec::new();
        for id in instances {
            if let Some(p) = self.of(design, id, signal) {
                if p.z {
                    return true;
                }
                todo.extend(&p.from);
            }
        }
        while let Some(s) = todo.pop() {
            if !seen.insert(s) {
                continue;
            }
            if let Some(p) = self.of(design, s.instance(), s) {
                if p.z {
                    return true;
                }
                todo.extend(&p.from);
            }
        }
        false
    }

    /// Whether a value has bits of a signal that can be z.
    pub fn passes_z(&mut self, design: &Design, e: &Expr) -> bool {
        let mut value = Passed::default();
        value.add(e);
        let mut signals = value.from.into_iter();
        signals.any(|s| self.can_be_z(design, [s.instance()], s))
    }
}

/// Where the contents of an instance are: in its module when the design is
/// not expanded.
pub(super) fn contents(design: &Design, id: InstanceId) -> InstanceId {
    design[id].module.unwrap_or(id)
}

/// An instance and all below it.
pub(super) fn subtree(design: &Design, id: InstanceId) -> impl Iterator<Item = InstanceId> + '_ {
    let mut todo = vec![id];
    let mut seen = HashSet::new();
    std::iter::from_fn(move || loop {
        let id = todo.pop()?;
        let at = contents(design, id);
        if seen.insert(at) {
            todo.extend(&design[at].children);
            return Some(id);
        }
    })
}

fn passed(design: &Design, id: InstanceId) -> HashMap<SignalId, Passed> {
    let inst = &design[id];
    let mut found = HashMap::new();
    for p in &inst.processes {
        assigned(&p.body, &mut found);
    }
    let port = |id: InstanceId, name: &str| {
        let i = &design[id];
        let direction = i.port(name)?.direction;
        let index = i.signals.iter().position(|s| *s.name == *name)?;
        Some((direction, SignalId::new(id, index)))
    };
    for j in joined(inst) {
        let nets = j.sides.each_ref().map(|side| {
            let mut nets = Vec::new();
            side.iter().for_each(|e| targets(e, &mut |s| nets.push(s)));
            nets
        });
        for &a in &nets[0] {
            for &b in &nets[1] {
                found.entry(a).or_default().from.push(b);
                found.entry(b).or_default().from.push(a);
            }
        }
    }
    for &c in &inst.children {
        for conn in &design[c].connections {
            let from = port(c, &conn.port);
            if let (Some((Direction::Out | Direction::InOut, from)), Some(e)) = (from, &conn.expr) {
                targets(e, &mut |s| found.entry(s).or_default().from.push(from));
            }
        }
    }
    for conn in &inst.connections {
        let to = port(id, &conn.port);
        if let (Some((Direction::In | Direction::InOut, to)), Some(e)) = (to, &conn.expr) {
            found.entry(to).or_default().add(e);
        }
    }
    found
}

fn assigned(s: &Stmt, found: &mut HashMap<SignalId, Passed>) {
    match s {
        Stmt::Assign { lhs, rhs, .. } => {
            for e in lhs {
                targets(e, &mut |s| found.entry(s).or_default().add(rhs));
            }
        }
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            assigned(then_branch, found);
            if let Some(s) = else_branch {
                assigned(s, found);
            }
        }
        Stmt::Case { items, default, .. } => {
            let bodies = items.iter().map(|i| &i.body);
            bodies
                .chain(default.as_deref())
                .for_each(|s| assigned(s, found));
        }
        Stmt::Block(v) => v.iter().for_each(|s| assigned(s, found)),
        Stmt::Loop { body, .. } => assigned(body, found),
        _ => {}
    }
}

/// Calls `f` on the signals that an assignment to `e` writes.
fn targets(e: &Expr, f: &mut impl FnMut(SignalId)) {
    match &e.kind {
        ExprKind::Signal { signal, .. } | ExprKind::Dynamic { signal, .. } => f(*signal),
        ExprKind::Slice { base, .. } | ExprKind::Select { base, .. } => targets(base, f),
        ExprKind::Concat(parts) => parts.iter().for_each(|e| targets(e, f)),
        _ => {}
    }
}
