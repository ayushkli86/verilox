// SPDX-License-Identifier: Apache-2.0
//! Static variables that a procedure reads before it assigns them: they keep
//! their value from one run to the next (LRM 6.21), as a signal does.

use std::collections::{BTreeMap, BTreeSet};

use verilox_span::Span;

use crate::cover::{covers_all, declared_full};
use crate::elab::Elab;
use crate::ir::{BinaryOp, Expr, ExprKind, Process, ProcessKind, SignalId, Stmt, UnaryOp};
use crate::lower::starting;
use crate::scope::Env;
use crate::ty::Ty;
use crate::{Signal, SignalKind};

/// A static variable declared in an `always` procedure.
pub(crate) struct Static {
    /// Its name in the IR, and the number it has there when a block before
    /// its own has a variable of that name.
    local: String,
    number: u32,
    /// Its hierarchical name.
    path: String,
    ty: Ty,
    span: Span,
    /// The value it is declared with, other than the defaults of its type.
    init: Option<Expr>,
}

/// The bits of each variable that every path so far assigns on which the
/// flags of the jumps in the key are not set.
type Done = BTreeMap<(String, BTreeSet<String>), Vec<(u32, u32)>>;

fn add(bits: &mut Vec<(u32, u32)>, low: u32, end: u32) {
    bits.push((low, end));
    bits.sort_unstable();
    let mut joined: Vec<(u32, u32)> = Vec::new();
    for (low, end) in bits.drain(..) {
        match joined.last_mut() {
            Some(last) if low <= last.1 => last.1 = last.1.max(end),
            _ => joined.push((low, end)),
        }
    }
    *bits = joined;
}

/// What is in both.
fn meet(a: &mut Done, b: &Done) {
    for (key, bits) in a {
        let other = b.get(key).map_or(&[][..], Vec::as_slice);
        let both = bits.iter().flat_map(|(low, end)| {
            let part = move |o: &(u32, u32)| (o.0.max(*low), o.1.min(*end));
            other.iter().map(part).filter(|(low, end)| low < end)
        });
        *bits = both.collect();
    }
}

/// Finds the variables that are read with bits no path has to have assigned.
struct Reads<'a> {
    statics: &'a [Static],
    /// Whether the procedure runs on a clock edge.
    clocked: bool,
    kept: BTreeSet<String>,
    assigned: BTreeSet<String>,
    /// The flags of the jumps that the statement is not skipped by.
    unset: BTreeSet<String>,
}

impl Reads<'_> {
    fn is_static(&self, name: &str) -> bool {
        self.statics.iter().any(|s| s.local == name)
    }

    fn read(&mut self, name: &str, low: u32, width: u32, done: &Done) {
        if !self.is_static(name) || self.kept.contains(name) {
            return;
        }
        let end = low.saturating_add(width);
        let here = done
            .iter()
            .filter(|((n, unset), _)| n == name && unset.is_subset(&self.unset));
        let mut bits = Vec::new();
        for (low, end) in here.flat_map(|(_, bits)| bits) {
            add(&mut bits, *low, *end);
        }
        if !bits.iter().any(|b| b.0 <= low && end <= b.1) {
            self.kept.insert(name.to_string());
        }
    }

    fn expr(&mut self, e: &Expr, done: &Done) {
        e.visit(&mut |e| match &e.kind {
            ExprKind::Local(name) => self.read(name, 0, e.width, done),
            ExprKind::LocalBits { name, lsb } => self.read(name, *lsb, e.width, done),
            _ => {}
        });
    }

    fn target(&mut self, e: &Expr, blocking: bool, done: &mut Done) {
        let (name, low) = match &e.kind {
            ExprKind::Local(name) => (name, 0),
            ExprKind::LocalBits { name, lsb } => (name, *lsb),
            ExprKind::Dynamic { index, .. } => return self.expr(index, done),
            ExprKind::Slice { base, .. } => return self.part(base, blocking, done),
            ExprKind::Select { base, index, .. } => {
                self.expr(index, done);
                return self.part(base, blocking, done);
            }
            _ => return,
        };
        if name.starts_with('$') {
            return done.retain(|(_, unset), _| !unset.contains(name));
        }
        if !self.is_static(name) {
            return;
        }
        self.assigned.insert(name.clone());
        match blocking {
            true => {
                let key = (name.clone(), self.unset.clone());
                let end = low.saturating_add(e.width);
                add(done.entry(key).or_default(), low, end);
            }
            false => drop(self.kept.insert(name.clone())),
        }
    }

    /// A target of which only a part is assigned.
    fn part(&mut self, e: &Expr, blocking: bool, done: &mut Done) {
        let mut own = done.clone();
        self.target(e, blocking, &mut own);
    }

    /// An `if` with the ones in its `else` branches; with `full` one of the
    /// conditions holds.
    fn if_chain(&mut self, s: &Stmt, full: bool, done: &mut Done) {
        let Stmt::If {
            cond,
            then_branch,
            else_branch,
            qualifier,
            ..
        } = s
        else {
            return self.stmt(s, done);
        };
        let full = full || (!self.clocked && declared_full(*qualifier, else_branch.as_deref()));
        self.expr(cond, done);
        if full && else_branch.is_none() {
            return self.stmt(then_branch, done);
        }
        if let Some(flags) = unset_flags(cond) {
            let around = self.unset.clone();
            self.unset.extend(flags);
            self.stmt(then_branch, done);
            self.unset = around;
            return;
        }
        let mut other = done.clone();
        self.stmt(then_branch, done);
        if let Some(s) = else_branch {
            self.if_chain(s, full, &mut other);
        }
        meet(done, &other);
    }

    fn stmt(&mut self, s: &Stmt, done: &mut Done) {
        match s {
            Stmt::Assign {
                lhs, rhs, blocking, ..
            } => {
                self.expr(rhs, done);
                lhs.iter().for_each(|e| self.target(e, *blocking, done));
            }
            Stmt::If { .. } => self.if_chain(s, false, done),
            Stmt::Case {
                selector,
                items,
                default,
                kind,
                full,
                ..
            } => {
                self.expr(selector, done);
                let labels: Vec<&Expr> = items.iter().flat_map(|i| &i.labels).collect();
                let full = *full || default.is_some() || covers_all(selector, &labels, *kind);
                let mut out: Option<Done> = (!full).then(|| done.clone());
                for i in items {
                    i.labels.iter().for_each(|l| self.expr(l, done));
                }
                for s in items.iter().map(|i| &i.body).chain(default.as_deref()) {
                    let mut own = done.clone();
                    self.stmt(s, &mut own);
                    match &mut out {
                        Some(out) => meet(out, &own),
                        None => out = Some(own),
                    }
                }
                *done = out.unwrap_or_default();
            }
            Stmt::Block(v) => v.iter().for_each(|s| self.stmt(s, done)),
            Stmt::Loop { body, .. } => self.stmt(body, &mut done.clone()),
            Stmt::Return(Some(e)) => self.expr(e, done),
            Stmt::Call(name, args) if !name.starts_with('$') => {
                args.iter().for_each(|e| self.target(e, true, done));
            }
            _ => {}
        }
    }
}

/// The flags of the condition of [`guarded`](crate::unroll::guarded).
fn unset_flags(cond: &Expr) -> Option<Vec<String>> {
    let ExprKind::Unary(UnaryOp::LogNot, any) = &cond.kind else {
        return None;
    };
    let mut flags = Vec::new();
    let mut open = vec![&**any];
    while let Some(e) = open.pop() {
        match &e.kind {
            ExprKind::Binary(BinaryOp::LogOr, a, b) => open.extend([&**a, &**b]),
            ExprKind::Local(name) if name.starts_with('$') => flags.push(name.clone()),
            _ => return None,
        }
    }
    Some(flags)
}

impl Elab<'_> {
    /// Notes the static variable `name` of a procedure, declared at `span` in
    /// the innermost block, and gives it a name of its own in the IR.
    pub(crate) fn declare_static(
        &mut self,
        env: &mut Env,
        name: &str,
        ty: &Ty,
        span: Span,
        init: Option<Expr>,
    ) {
        let local = env.local_name(name);
        let mut number = 1;
        for s in self.statics.iter().filter(|s| s.local.starts_with(&local)) {
            if s.span == span {
                return env.renumber(name, s.number);
            }
            if s.local == local || s.local[local.len()..].starts_with("##") {
                number = number.max(s.number + 1);
            }
        }
        env.renumber(name, number);
        let blocks = self.jumps.blocks();
        let path = blocks.chain([name.to_string()]).collect::<Vec<_>>();
        self.statics.push(Static {
            local: env.local_name(name),
            number,
            path: env.qualify(&path.join(".")),
            ty: ty.clone(),
            span,
            init,
        });
    }

    /// Makes signals of the static variables that keep a value in `body`, and
    /// returns the processes that give them the first one.
    pub(crate) fn keep_statics(
        &mut self,
        body: &mut Stmt,
        clocked: bool,
        scope: &str,
    ) -> Vec<Process> {
        let statics = std::mem::take(&mut self.statics);
        let Some(id) = self.current().filter(|_| !statics.is_empty()) else {
            return Vec::new();
        };
        let mut reads = Reads {
            statics: &statics,
            clocked,
            kept: BTreeSet::new(),
            assigned: BTreeSet::new(),
            unset: BTreeSet::new(),
        };
        reads.stmt(body, &mut Done::new());
        let (kept, assigned) = (reads.kept, reads.assigned);
        let is_kept = |s: &Static| {
            s.init.is_some() || (kept.contains(&s.local) && assigned.contains(&s.local))
        };
        let mut signals: BTreeMap<String, SignalId> = BTreeMap::new();
        let mut initial = Vec::new();
        for s in statics.into_iter().filter(is_kept) {
            let declared = &mut self.instances[id].signals;
            let mut name = s.path.clone();
            let mut n = 1;
            while declared.iter().any(|d| d.name == name) {
                n += 1;
                name = format!("{}#{n}", s.path);
            }
            let signal = SignalId::new(id, declared.len());
            declared.push(Signal {
                name,
                kind: SignalKind::Var,
                ty: s.ty.clone(),
                implicit: false,
                attributes: crate::list::List::default(),
                span: s.span,
            });
            let first = || s.ty.has_defaults().then(|| starting(&s.ty, s.span));
            if let Some(rhs) = s.init.or_else(first) {
                let mut place = Expr {
                    kind: ExprKind::Local(s.local.clone()),
                    width: crate::lower::total_width(&s.ty).max(1),
                    signed: s.ty.signed,
                    span: s.span,
                };
                place.name_locals(&|_| Some(signal));
                initial.push(Process {
                    kind: ProcessKind::Initial,
                    implicit: false,
                    events: Vec::new(),
                    body: Stmt::Assign {
                        lhs: vec![place],
                        rhs,
                        blocking: true,
                        span: s.span,
                    },
                    scope: scope.to_string(),
                    span: s.span,
                });
            }
            signals.insert(s.local, signal);
        }
        if !signals.is_empty() {
            body.name_locals(&|name| signals.get(name).copied());
        }
        initial
    }
}
