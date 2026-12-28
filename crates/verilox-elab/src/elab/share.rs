// SPDX-License-Identifier: Apache-2.0
//! An instance equal to one that is already elaborated is a copy of it, with
//! its own path and IDs.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;

use verilox_hir::Definition;
use verilox_span::Span;
use verilox_syntax::SyntaxNode;

use super::interfaces::Bindings;
use super::{Elab, InstState, Override, OvrVal, ParamType, Spawn, MAX_DEPTH};
use crate::scope::{FrameId, Sym};
use crate::ty::{Ty, Value};
use crate::{BoundPort, Instance, InstanceId};

/// What an instance and those below it depend on besides the definition, the
/// parameter overrides and the bound interfaces.
#[derive(Clone, Debug, Default)]
pub(super) struct Context {
    /// Depends on the position in the hierarchy or on the instantiation.
    pub unique: bool,
    /// Names looked for in the instances above without finding one.
    pub not_above: HashSet<Rc<str>>,
    /// Levels of instances.
    pub height: usize,
}

impl Context {
    pub fn include(&mut self, below: &Context) {
        self.not_above.extend(below.not_above.iter().cloned());
        self.height = self.height.max(below.height + 1);
    }
}

/// An elaborated instance with everything below it.
#[derive(Debug)]
pub(super) struct Finished {
    node: SyntaxNode,
    overrides: Vec<Override>,
    ifaces: Bindings,
    first: InstanceId,
    instances: usize,
    loop_blocks: usize,
    context: Rc<Context>,
}

impl Finished {
    fn has_inputs(&self, s: &Spawn, overrides: &[Override]) -> bool {
        self.node == s.def.node
            && self.ifaces == s.ifaces
            && self.overrides.len() == overrides.len()
            && self
                .overrides
                .iter()
                .zip(overrides)
                .all(|(a, b)| a.name == b.name && a.pos == b.pos && a.val == b.val)
    }
}

/// Instances `from..from + count` copied to `to..to + count`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Copied {
    from: usize,
    to: usize,
    count: usize,
}

impl Copied {
    /// The one of `copies` that made `id`, with the instance it is a copy of.
    pub fn find(copies: &[Copied], id: InstanceId) -> Option<(Copied, InstanceId)> {
        let i = copies.partition_point(|c| c.to <= id.slot());
        let copied = *copies.get(i.checked_sub(1)?)?;
        let k = id.slot() - copied.to;
        (k < copied.count).then(|| (copied, InstanceId::from_slot(copied.from + k)))
    }

    fn id(self, id: InstanceId) -> InstanceId {
        match id.slot().checked_sub(self.from) {
            Some(k) if k < self.count => InstanceId::from_slot(self.to + k),
            _ => id,
        }
    }

    fn instance(self, inst: &Instance) -> Instance {
        let mut out = inst.clone();
        for c in &mut out.children {
            *c = self.id(*c);
        }
        for p in &mut out.processes {
            p.visit_signals_mut(&mut |s| s.inst = self.id(s.inst));
        }
        for f in &mut out.functions {
            f.body.visit_signals_mut(&mut |s| s.inst = self.id(s.inst));
        }
        for c in &mut out.connections {
            if let Some(e) = &mut c.expr {
                e.visit_signals_mut(&mut |s| s.inst = self.id(s.inst));
            }
            for i in c.interface.iter_mut().flat_map(|i| &mut i.instances) {
                *i = self.id(*i);
            }
        }
        for j in &mut out.joined {
            j.port.inst = self.id(j.port.inst);
            let nets = j.nets.iter_mut();
            nets.for_each(|e| e.visit_signals_mut(&mut |s| s.inst = self.id(s.inst)));
        }
        out.parent = out.parent.map(|p| self.id(p));
        let mut bound = crate::list::List::default();
        for b in out.interface_ports.iter() {
            bound.push(BoundPort {
                interface: self.id(b.interface),
                ..b.clone()
            });
        }
        out.interface_ports = bound;
        out
    }

    fn sym(self, sym: &mut Sym, frames: &HashMap<FrameId, FrameId>) {
        match sym {
            Sym::Signal { id: Some(s), .. } => s.inst = self.id(s.inst),
            Sym::Instance(id) => *id = self.id(*id),
            Sym::InstArray(v) | Sym::IfaceArray { elements: v, .. } => {
                let v = Rc::make_mut(v).iter_mut();
                v.for_each(|(_, id)| *id = self.id(*id));
            }
            Sym::IfacePort { iface: Some(i), .. } => *i = self.id(*i),
            Sym::GenBlock(f) => *f = frames.get(f).copied().unwrap_or(*f),
            Sym::GenArray(v) => {
                for (_, f, _) in Rc::make_mut(v) {
                    *f = frames.get(f).copied().unwrap_or(*f);
                }
            }
            Sym::Func { frames: of, .. } | Sym::Task { frames: of, .. } => {
                for f in of {
                    *f = frames.get(f).copied().unwrap_or(*f);
                }
            }
            Sym::Const { .. }
            | Sym::Type(_)
            | Sym::Signal { id: None, .. }
            | Sym::IfacePort { iface: None, .. }
            | Sym::Modport(_) => {}
        }
    }
}

pub(super) fn inputs_key(def: &Definition, overrides: &[Override], ifaces: &Bindings) -> String {
    let mut key = def.name.clone();
    for o in overrides {
        match (&o.name, o.pos) {
            (Some(n), _) => _ = write!(key, " {n}="),
            (None, Some(p)) => _ = write!(key, " {p}="),
            (None, None) => key.push(' '),
        }
        match &o.val {
            OvrVal::Value(v, _) => key.push_str(&v.display()),
            OvrVal::Type(t) => key.push_str(&t.display()),
            OvrVal::Written(_) => key.push('?'),
            OvrVal::Empty => {}
        }
    }
    let mut ifaces: Vec<_> = ifaces.iter().collect();
    ifaces.sort();
    for (port, binding) in ifaces {
        _ = write!(key, " {port}:{binding:?}");
    }
    key
}

/// `key` with the value of the override `at`.
fn add_bound(key: &str, at: usize, value: &Value) -> String {
    format!("{key} {at}={}", value.display())
}

impl Elab<'_> {
    /// Marks the instances being elaborated from level `from` down as ones
    /// without equals.
    pub(crate) fn unique_below(&mut self, from: usize) {
        for st in self.stack.iter_mut().skip(from) {
            st.context.unique = true;
        }
    }

    /// Marks the innermost instance being elaborated as one without equals.
    pub(super) fn this_unique(&mut self) {
        self.unique_below(self.stack.len().saturating_sub(1));
    }

    /// Span of the instance being elaborated, for a node without one.
    pub(crate) fn own_span(&mut self, id: InstanceId) -> Span {
        self.this_unique();
        self.instances[id].span
    }

    /// Records that no instance above is named `name`.
    pub(crate) fn not_above(&mut self, name: &str) {
        if let Some(st) = self.stack.last_mut() {
            if !st.context.not_above.contains(name) {
                st.context.not_above.insert(name.into());
            }
        }
    }

    /// Keeps the instance `st`, elaborated with the inputs of `s`, for
    /// [`Elab::copy_equal`].
    pub(super) fn finish(&mut self, st: InstState, s: Spawn, loop_blocks: usize) {
        self.check_var_drivers(st.id);
        self.weak_pulls(st.id);
        if let Some(parent) = self.stack.last_mut() {
            parent.context.include(&st.context);
        }
        if st.context.unique || !self.share {
            return;
        }
        self.finished
            .entry(inputs_key(s.def, &st.overrides, &s.ifaces))
            .or_default()
            .push(Finished {
                node: s.def.node.clone(),
                overrides: st.overrides,
                ifaces: s.ifaces,
                first: st.id,
                instances: self.instances.len() - st.id.slot(),
                loop_blocks: self.loop_blocks - loop_blocks,
                context: Rc::new(st.context),
            });
    }

    /// Gives the override `at` of the instance being elaborated the value of
    /// its parameter.
    pub(super) fn bind_override(&mut self, at: usize, declared: &ParamType, v: &Value, t: &Ty) {
        let Some(st) = self.stack.last_mut().filter(|_| self.share) else {
            return;
        };
        let next = add_bound(&st.bound, at, v);
        let before = std::mem::replace(&mut st.bound, next);
        let entry = self.param_types.entry(before);
        entry.or_insert_with(|| (at, declared.clone()));
        if let Some(o) = st.overrides.get_mut(at) {
            o.val = OvrVal::Value(v.clone(), t.clone());
        }
    }

    /// The overrides of `s` with the values they have when its parameters are
    /// declared like those of instances with the same values before them.
    fn bound_overrides(&mut self, s: &Spawn) -> Option<Vec<Override>> {
        let waits = |o: &Override| matches!(o.val, OvrVal::Written(_));
        if !s.overrides.iter().any(waits) {
            return None;
        }
        let mut overrides = s.overrides.clone();
        let mut bound = inputs_key(s.def, &overrides, &s.ifaces);
        while let Some((at, declared)) = self.param_types.get(&bound).cloned() {
            let o = overrides.get_mut(at)?;
            let OvrVal::Written(w) = &o.val else {
                return None;
            };
            let (v, t) = self.param_value(&w.env, &w.node, &declared);
            bound = add_bound(&bound, at, &v);
            o.val = OvrVal::Value(v, t);
        }
        Some(overrides)
    }

    /// Whether elaborating `s` here gives the same result as `f`, apart from
    /// paths and IDs.
    fn same_here(&self, f: &Finished, s: &Spawn, overrides: &[Override]) -> bool {
        let used = self.instances.len().saturating_add(self.loop_blocks);
        f.has_inputs(s, overrides)
            && self.stack.len() + f.context.height <= MAX_DEPTH
            && used.saturating_add(f.instances + f.loop_blocks) <= self.max_instances()
            && !f.context.not_above.contains(s.name.as_str())
            && self.stack.iter().all(|st| {
                let above = &self.instances[st.id];
                !f.context.not_above.contains(above.name.as_str())
                    && !f.context.not_above.contains(above.definition.as_str())
            })
    }

    /// Instantiates `s` as a copy of an equal instance, if there is one.
    pub(super) fn copy_equal(&mut self, s: &Spawn, span: Span) -> Option<InstanceId> {
        if !s.inherited.is_empty() {
            return None;
        }
        let bound = self.bound_overrides(s);
        let overrides = bound.as_deref().unwrap_or(&s.overrides);
        let f = self
            .finished
            .get(&inputs_key(s.def, overrides, &s.ifaces))?
            .iter()
            .find(|f| self.same_here(f, s, overrides))?;
        let copied = Copied {
            from: f.first.slot(),
            to: self.instances.len(),
            count: f.instances,
        };
        let context = f.context.clone();
        self.loop_blocks += f.loop_blocks;
        let old_root = self.instances[f.first].path.len();
        for k in 0..copied.count {
            let from = &self.instances[InstanceId::from_slot(copied.from + k)];
            let mut inst = copied.instance(from);
            inst.path.replace_range(..old_root, &s.path);
            if k == 0 {
                inst.name.clone_from(&s.name);
                inst.parent = s.parent;
                inst.span = span;
            }
            self.instances.alloc(inst);
        }
        self.copies.push(copied);
        if let Some(parent) = self.stack.last_mut() {
            parent.context.include(&context);
        }
        Some(InstanceId::from_slot(copied.to))
    }

    /// The outermost scope of an instance. A copied instance gets its own
    /// scopes when they are first needed.
    pub(crate) fn inst_frame(&mut self, id: InstanceId) -> Option<FrameId> {
        if let Some(&f) = self.inst_frames.get(&id) {
            return Some(f);
        }
        if let Some(module) = self.instances[id].module {
            return self.inst_frame(module);
        }
        let (copied, source) = Copied::find(&self.copies, id)?;
        let from = self.inst_frame(source)?;
        let root = self.copy_frames(from, copied);
        self.inst_frames.insert(id, root);
        Some(root)
    }

    fn copy_frames(&mut self, root: FrameId, copied: Copied) -> FrameId {
        let copy = self.new_frame();
        let mut frames = HashMap::from([(root, copy)]);
        let mut todo = vec![root];
        while let Some(f) = todo.pop() {
            let mut inner = Vec::new();
            for sym in self.frames[f].names.values() {
                match sym {
                    Sym::GenBlock(g) => inner.push(*g),
                    Sym::GenArray(v) => inner.extend(v.iter().map(|(_, g, _)| *g)),
                    _ => {}
                }
            }
            for g in inner {
                if let Entry::Vacant(e) = frames.entry(g) {
                    e.insert(self.new_frame());
                    todo.push(g);
                }
            }
        }
        for (&from, &to) in &frames {
            let mut frame = self.frames[from].clone();
            for sym in frame.names.values_mut() {
                copied.sym(sym, &frames);
            }
            self.frames[to] = frame;
            if let Some((id, scope)) = self.block_scopes.get(&from) {
                let block = (copied.id(*id), scope.clone());
                self.block_scopes.insert(to, block);
            }
        }
        copy
    }
}
