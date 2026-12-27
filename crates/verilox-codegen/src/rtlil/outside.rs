// SPDX-License-Identifier: Apache-2.0
//! Signals that an instance names up or across the hierarchy.

use std::collections::HashMap;

use verilox_elab::internal::same_contents;
use verilox_elab::ir::{Expr, ExprKind};
use verilox_elab::{Design, InstanceId, InstanceKind, SignalId};

use super::stmt_exprs;

/// The signals of other instances, without interfaces, that the processes,
/// functions and connections in `reader` name, in the order they do.
pub fn outside(design: &Design, reader: InstanceId) -> Vec<SignalId> {
    let inst = &design[reader];
    let mut found = Vec::new();
    let mut note = |e: &Expr| {
        if let ExprKind::Signal { signal, .. } | ExprKind::Dynamic { signal, .. } = e.kind {
            let at = signal.instance();
            if at != reader && design[at].kind != InstanceKind::Interface {
                found.push(signal);
            }
        }
    };
    for p in &inst.processes {
        for event in &p.events {
            event.expr.visit(&mut note);
        }
        stmt_exprs(&p.body, &mut note);
    }
    for f in &inst.functions {
        stmt_exprs(&f.body, &mut note);
    }
    for &child in &inst.children {
        let connections = design[child].connections.iter();
        connections
            .filter_map(|c| c.expr.as_ref())
            .for_each(|e| e.visit(&mut note));
    }
    found
}

/// An instance and the ones above it, innermost first.
pub fn above(design: &Design, id: InstanceId) -> impl Iterator<Item = InstanceId> + '_ {
    std::iter::successors(Some(id), |&i| design[i].parent)
}

/// For each instance the one whose RTLIL module stands for it. Those have the
/// same contents, and the same signal above them or the same place in them
/// wherever something inside names a signal up or across the hierarchy.
pub fn same_modules(design: &Design) -> Vec<InstanceId> {
    let same = same_contents(design, true);
    if !design.expanded {
        return same;
    }
    let mut names: HashMap<InstanceId, Vec<(InstanceId, SignalId)>> = HashMap::new();
    for (reader, _) in design.instances() {
        for s in outside(design, reader) {
            if above(design, s.instance()).all(|i| i != reader) {
                let around = above(design, reader);
                around.for_each(|i| names.entry(i).or_default().push((reader, s)));
            }
        }
    }
    let mut firsts = HashMap::new();
    let mut out = Vec::new();
    for ((id, inst), first) in design.instances().zip(same) {
        let Some(names) = names.get(&id) else {
            out.push(first);
            continue;
        };
        let inside = |i: InstanceId| design[i].path.strip_prefix(inst.path.as_str());
        let key = names.iter().map(|&(reader, s)| {
            let at = s.instance();
            let place = match above(design, at).any(|i| i == id) {
                true => (inside(at), None),
                false => (None, Some(at)),
            };
            (inside(reader), place, s.index())
        });
        let key: Vec<_> = key.collect();
        out.push(*firsts.entry((first, key)).or_insert(id));
    }
    out
}
