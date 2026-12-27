// SPDX-License-Identifier: Apache-2.0
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use verilox_const::{Bit, LogicVec};
use verilox_elab::internal::{covers_all, declared_full, Range};
use verilox_elab::ir::{self, CaseItem, CaseKind, Edge, ExprKind, Qualifier, Stmt};
use verilox_elab::{Design, Direction, InstanceId, SignalId};
use verilox_span::Span;

use crate::given::apply;
use crate::node::{
    exponent, is_operator, is_replication, replaced, ByPart, ByValue, Node, NodeRef,
};
use crate::select::SignalBits;

/// A variable whose value a process tracks.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Key {
    Sig(SignalId),
    Local(String),
}

type V = NodeRef;

fn val(node: Node) -> V {
    node.into()
}

/// Bits `lsb..lsb + width` of a variable and their value.
#[derive(Clone, Debug)]
struct Piece {
    lsb: u32,
    width: u32,
    val: V,
    /// Width of `val`, wider than `width` when an assignment truncated it.
    src: u32,
}

/// Shared pieces are the same in the states of two branches.
type State = BTreeMap<Key, Rc<Vec<Piece>>>;

/// Bits `lsb..lsb + width` of a signal and the value a process gives them.
pub(crate) struct Seg {
    pub lsb: u32,
    pub width: u32,
    pub node: V,
}

/// A write through a run-time index, such as `mem[addr] <= data`, to bits
/// `lsb..lsb + width` of the word.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MemWrite {
    pub sig: SignalId,
    pub addr: V,
    pub lsb: u32,
    pub width: u32,
    pub data: V,
    pub conds: Vec<V>,
    /// The bits of the memory it may change.
    pub reach: Reach,
    pub blocking: bool,
    pub element: V,
}

/// Bits that a write can change: `width` bits from `first` or any number of
/// steps from it, as far as they are in `low..end`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reach {
    low: i64,
    end: i64,
    first: i64,
    step: i64,
    width: i64,
}

impl Reach {
    /// Exactly the bits `lsb..lsb + width`.
    pub fn exact(lsb: u32, width: u32) -> Reach {
        let (low, width) = (i64::from(lsb), i64::from(width));
        Reach {
            low,
            end: low + width,
            first: low,
            step: 0,
            width,
        }
    }

    pub fn meets(&self, other: &Reach) -> bool {
        if self.low >= other.end || other.low >= self.end {
            return false;
        }
        let step = gcd(self.step, other.step);
        let apart = other.first.saturating_sub(self.first);
        // `other` may start below the last bit of `self` or end above the first.
        let above = match step {
            0 => apart.saturating_add(other.width - 1),
            _ => apart.saturating_add(other.width - 1).rem_euclid(step),
        };
        (0..self.width.saturating_add(other.width) - 1).contains(&above)
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    match b {
        0 => a,
        _ => gcd(b, a % b),
    }
}

/// What a process does: the final value of every bit range it assigns.
pub(crate) struct Outcome {
    pub values: Vec<(SignalId, Seg)>,
    pub mem_writes: Vec<MemWrite>,
    pub task_args: Vec<V>,
    /// Every signal the process reads, including values it wrote first.
    pub reads: BTreeSet<SignalId>,
    /// Loops whose iterations are not known.
    pub loops: Vec<Span>,
    /// What the analysis leaves out, and where.
    pub unfollowed: Vec<(Span, String)>,
}

/// Most nodes of a value whose branches are sliced instead of the whole.
const SPLIT: u32 = 256;

/// `v` with a slice of a choice that can hold made in its branches, so that
/// `hold` stands for the bits of the driver alone.
pub(crate) fn held_apart(v: &V) -> V {
    if !v.holds() || v.size() > SPLIT {
        return V::clone(v);
    }
    match &**v {
        Node::Mux {
            cond,
            then_value,
            else_value,
            parallel,
        } => val(Node::Mux {
            cond: V::clone(cond),
            then_value: held_apart(then_value),
            else_value: held_apart(else_value),
            parallel: *parallel,
        }),
        Node::Slice { base, lsb, width } => {
            let Node::Mux {
                cond,
                then_value,
                else_value,
                parallel,
            } = &**base
            else {
                return V::clone(v);
            };
            let part = |x: &V| match **x {
                Node::Hold => V::clone(x),
                _ => held_apart(&cut(V::clone(x), *lsb, *width, u32::MAX)),
            };
            val(Node::Mux {
                cond: V::clone(cond),
                then_value: part(then_value),
                else_value: part(else_value),
                parallel: *parallel,
            })
        }
        _ => V::clone(v),
    }
}

pub(crate) fn slice(v: V, off: u32, width: u32, total: u32) -> V {
    if off == 0 && width >= total {
        return v;
    }
    val(match &*v {
        Node::Slice { base, lsb, .. } => Node::Slice {
            base: V::clone(base),
            lsb: lsb.saturating_add(off),
            width,
        },
        Node::Const(c) => Node::Const(c.part_select(Some(i64::from(off)), width)),
        _ => return part_of_concat(&v, off, width).unwrap_or_else(|| slice_node(&v, off, width)),
    })
}

/// A condition: an operator with a one-bit result.
fn logic(op: &'static str, args: Vec<V>) -> V {
    val(Node::Op {
        op: op.into(),
        args,
        width: 1,
        signed: false,
    })
}

fn concat(args: Vec<V>, width: u32) -> V {
    val(Node::Op {
        op: "{}".into(),
        args,
        width,
        signed: false,
    })
}

/// `v` with the zeros above it written out, for where the number of its
/// bits matters.
pub(crate) fn exact(v: V, width: u32) -> V {
    let pad = v.width().map_or(0, |w| width.saturating_sub(w));
    if pad == 0 {
        return v;
    }
    match &*v {
        Node::Const(c) => val(Node::Const(c.clone().with_signed(false).resize(width))),
        _ => concat(vec![val(Node::Const(LogicVec::zeros(pad))), v], width),
    }
}

/// `v`, of `width` bits, with its sign extended to `to` bits when `signed`
/// (LRM 11.8.2).
fn extend(v: V, width: u32, to: u32, signed: bool) -> V {
    let pad = to.saturating_sub(width);
    let Some(top) = width.checked_sub(1).filter(|_| pad > 0 && signed) else {
        return v;
    };
    let v = match &*v {
        Node::Const(c) => return val(Node::Const(c.clone().with_signed(true).resize(to))),
        Node::Op { op, args, .. } if op == "$signed" => match args.as_slice() {
            [a] if a.width() == Some(width) => V::clone(a),
            _ => v,
        },
        _ => v,
    };
    let sign = val(Node::Op {
        op: format!("{{{pad}{{}}}}").into(),
        args: vec![cut(V::clone(&v), top, 1, width)],
        width: pad,
        signed: false,
    });
    concat(vec![sign, v], to)
}

/// `v`, the value of `e` in a context of `width` bits, extended to them
/// where the operators in it do not say how.
fn extend_leaf(v: V, e: &ir::Expr, width: u32, signed: bool) -> V {
    match &*v {
        Node::Op { width: w, .. } if *w >= width => v,
        Node::Mux { .. } if matches!(e.kind, ExprKind::Cond(..)) => v,
        _ => extend(v, e.width, width, signed),
    }
}

pub(crate) fn concat_parts(v: &V) -> Option<(&[V], u32)> {
    match &**v {
        Node::Op {
            op, args, width, ..
        } if op == "{}" => Some((args, *width)),
        _ => None,
    }
}

/// The bits `off..off + width` of a concatenation, taken from the operands
/// that have them. `None` when it is none, or when it would take an operand
/// apart that is one itself, which a shift in a loop does over and over.
fn part_of_concat(v: &V, off: u32, width: u32) -> Option<V> {
    let (mut v, mut off) = (v, off);
    let mut inside = false;
    loop {
        if let Some((copy, low)) = one_copy(v, off, width) {
            (v, off, inside) = (copy, low, true);
            continue;
        }
        let Some((parts, top)) = concat_parts(v) else {
            break;
        };
        let mut high = top;
        let mut whole = None;
        for part in parts {
            let low = high.checked_sub(part.width()?)?;
            if low <= off {
                whole = (off.checked_add(width)? <= high).then_some((part, low));
                break;
            }
            high = low;
        }
        let Some((part, low)) = whole else {
            let across = across_parts(parts, top, off, width);
            return across.or_else(|| inside.then(|| slice_node(v, off, width)));
        };
        (v, off, inside) = (part, off - low, true);
    }
    inside.then(|| cut(V::clone(v), off, width, v.width().unwrap_or(0)))
}

/// The operand of a replication and the place in it of bits
/// `off..off + width`, when a single copy has them.
fn one_copy(v: &V, off: u32, width: u32) -> Option<(&V, u32)> {
    let Node::Op {
        op,
        args,
        width: total,
        ..
    } = &**v
    else {
        return None;
    };
    let [part] = args.as_slice() else {
        return None;
    };
    let size = part.width().filter(|w| is_replication(op) && *w > 0)?;
    let low = off % size;
    let inside = off.checked_add(width)? <= *total && low.checked_add(width)? <= size;
    inside.then_some((part, low))
}

fn across_parts(parts: &[V], top: u32, off: u32, width: u32) -> Option<V> {
    let end = off.checked_add(width)?;
    let mut out = Vec::new();
    let mut high = top;
    for part in parts {
        let size = part.width()?;
        let low = high.checked_sub(size)?;
        let (from, to) = (low.max(off), high.min(end));
        if from == low && to == high {
            out.push(V::clone(part));
        } else if from < to {
            if concat_parts(part).is_some() {
                return None;
            }
            out.push(cut(V::clone(part), from - low, to - from, size));
        }
        if low <= off {
            break;
        }
        high = low;
    }
    Some(concat(out, width))
}

fn slice_node(base: &V, lsb: u32, width: u32) -> V {
    val(Node::Slice {
        base: V::clone(base),
        lsb,
        width,
    })
}

/// `slice` for a running value; bits above the value are 0.
pub(crate) fn cut(v: V, off: u32, width: u32, total: u32) -> V {
    if off == 0 && width >= total {
        return v;
    }
    let inside = v
        .width()
        .map_or(width, |w| w.saturating_sub(off).min(width));
    if inside == 0 {
        return val(Node::Const(LogicVec::zeros(width)));
    }
    if off == 0 && v.width() == Some(inside) {
        return v;
    }
    let width = inside;
    let kind = match &*v {
        Node::Signal { signal, lsb, .. } => Node::Signal {
            signal: *signal,
            lsb: lsb.saturating_add(off),
            width,
        },
        Node::Slice { base, lsb, .. } => Node::Slice {
            base: V::clone(base),
            lsb: lsb.saturating_add(off),
            width,
        },
        Node::Const(c) => Node::Const(c.part_select(Some(i64::from(off)), width)),
        _ => return part_of_concat(&v, off, width).unwrap_or_else(|| slice_node(&v, off, width)),
    };
    val(kind)
}

/// Bits `at..at + width` of a value of `total` bits, x for those it does not
/// have and where the position is not known.
fn part_of(v: V, at: Option<i64>, width: u32, total: u32) -> V {
    let xs = |n: i64| {
        let n = u32::try_from(n).ok().filter(|&n| n > 0)?;
        Some(val(Node::Const(LogicVec::xs(n))))
    };
    let Some(at) = at else {
        return val(Node::Const(LogicVec::xs(width)));
    };
    let end = at.saturating_add(i64::from(width));
    let (start, stop) = (at.max(0), end.min(i64::from(total)));
    let inside = u32::try_from(start).ok().zip(
        u32::try_from(stop.saturating_sub(start))
            .ok()
            .filter(|&n| n > 0),
    );
    let Some((start, n)) = inside else {
        return val(Node::Const(LogicVec::xs(width)));
    };
    let found = cut(v, start, n, total);
    if n == width {
        return found;
    }
    let above = xs(end - stop);
    let below = xs(i64::from(start) - at);
    let parts = above.into_iter().chain([found]).chain(below);
    concat(parts.collect(), width)
}

fn not(c: V) -> V {
    fold(logic("!", vec![c]))
}

fn truth(v: &V) -> Option<bool> {
    match &**v {
        Node::Const(c) => c.to_bool(),
        _ => None,
    }
}

fn constant(v: &V) -> Option<LogicVec> {
    match &**v {
        Node::Const(c) => Some(c.clone()),
        _ => None,
    }
}

/// The number that a constant index of signedness `signed` is.
fn position(index: &V, signed: bool) -> Option<i64> {
    match &**index {
        Node::Const(c) => c.clone().with_signed(signed).to_i64(),
        _ => None,
    }
}

fn bit(b: bool) -> V {
    val(Node::Const(LogicVec::from_u64(1, u64::from(b), false)))
}

/// Simplifies conditions on constants, such as those parameters produce, and
/// computes operators on them.
fn fold(v: V) -> V {
    let folded = match &*v {
        Node::Mux {
            cond,
            then_value: then,
            else_value: els,
            ..
        } => match truth(cond) {
            Some(true) => Some(V::clone(then)),
            Some(false) => Some(V::clone(els)),
            None => None,
        },
        Node::Op {
            op,
            args,
            width,
            signed,
        } => fold_op(op, args).or_else(|| {
            let known: Option<Vec<LogicVec>> = args.iter().map(constant).collect();
            let v = compute(op, &known?, *width, *signed)?;
            Some(val(Node::Const(v.with_signed(*signed && *width > 1))))
        }),
        _ => None,
    };
    folded.unwrap_or(v)
}

fn compute(op: &str, args: &[LogicVec], width: u32, signed: bool) -> Option<LogicVec> {
    let equal: fn(&LogicVec, &LogicVec) -> LogicVec = match op {
        "==" => LogicVec::logic_eq,
        "!=" => LogicVec::logic_ne,
        "===" => LogicVec::case_eq,
        "!==" => LogicVec::case_ne,
        _ => return apply(op, args, width, signed),
    };
    let [a, b] = args else { return None };
    let widest = a.width().max(b.width());
    let to = |v: &LogicVec| v.clone().with_signed(signed).resize(widest);
    Some(equal(&to(a), &to(b)))
}

fn fold_op(op: &str, args: &[V]) -> Option<V> {
    let truths: Vec<Option<bool>> = args.iter().map(truth).collect();
    match op {
        "!" if truths.len() == 1 => truths[0].map(|b| bit(!b)),
        "&&" | "||" if args.len() == 2 && truths.contains(&Some(op == "&&")) => {
            let other = usize::from(truths[0] == Some(op == "&&"));
            let other = &args[other];
            (is_bool(other) || truth(other).is_some()).then(|| match truth(other) {
                Some(t) => bit(t),
                None => V::clone(other),
            })
        }
        "&&" if truths.contains(&Some(false)) => Some(bit(false)),
        "||" if truths.contains(&Some(true)) => Some(bit(true)),
        "&&" | "||" if truths.iter().all(|t| t.is_some()) => {
            Some(bit(truths.iter().flatten().fold(op == "&&", |acc, &t| {
                if op == "&&" {
                    acc && t
                } else {
                    acc || t
                }
            })))
        }
        _ => None,
    }
}

/// What the labels of a `case` are compared with.
struct Selector {
    value: V,
    /// Width and signedness of the comparisons (LRM 12.5.1).
    width: u32,
    signed: bool,
    kind: CaseKind,
    branch: Branch,
    /// Whether the labels cover every value.
    complete: bool,
}

/// Value of an expression read outside any process and design.
pub(crate) fn pure(e: &ir::Expr) -> V {
    Exec::default().eval(e)
}

/// Value of an expression of `instance` read outside any process.
pub(crate) fn value(design: &Design, instance: InstanceId, e: &ir::Expr) -> V {
    let mut ex = Exec {
        design: Some((design, instance)),
        ..Exec::default()
    };
    ex.eval(e)
}

/// Value that an input port of `width` bits gets from an expression of
/// `parent`, as if assigned (LRM 23.3.3).
pub(crate) fn port_value(
    design: &Design,
    parent: Option<InstanceId>,
    e: &ir::Expr,
    width: u32,
) -> V {
    let mut ex = Exec {
        design: parent.map(|p| (design, p)),
        ..Exec::default()
    };
    ex.assigned(e, width)
}

/// A signal of `width` bits assigned to `to` bits.
pub(crate) fn signal_value(sig: SignalId, width: u32, to: u32, signed: bool) -> V {
    let v = val(Node::Signal {
        signal: sig,
        lsb: 0,
        width,
    });
    extend(v, width, to, signed)
}

/// Calls `f` on every expression in `s`.
fn exprs(s: &Stmt, f: &mut impl FnMut(&ir::Expr)) {
    match s {
        Stmt::Assign { lhs, rhs, .. } => {
            lhs.iter().for_each(|e| e.visit(f));
            rhs.visit(f);
        }
        Stmt::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            cond.visit(f);
            exprs(then_branch, f);
            if let Some(s) = else_branch {
                exprs(s, f);
            }
        }
        Stmt::Case {
            selector,
            items,
            default,
            ..
        } => {
            selector.visit(f);
            for i in items {
                i.labels.iter().for_each(|e| e.visit(f));
                exprs(&i.body, f);
            }
            if let Some(s) = default {
                exprs(s, f);
            }
        }
        Stmt::Block(v) => v.iter().for_each(|s| exprs(s, f)),
        Stmt::Loop { body, .. } => exprs(body, f),
        Stmt::Call(_, args) => args.iter().for_each(|e| e.visit(f)),
        Stmt::Return(Some(e)) => e.visit(f),
        _ => {}
    }
}

/// The bits of signals that the statements of a process name, without what
/// the functions they call read; `None` when they call none.
pub(crate) fn named_with_calls(p: &ir::Process) -> Option<Vec<SignalBits>> {
    let mut named = Vec::new();
    let mut calls = false;
    exprs(&p.body, &mut |e| match &e.kind {
        ExprKind::Signal { signal, lsb, .. } => {
            named.push(SignalBits::new(*signal, *lsb, e.width));
        }
        ExprKind::Dynamic { signal, .. } => named.push(SignalBits::all(*signal)),
        ExprKind::Call(name, _) => calls |= !name.starts_with('$'),
        _ => {}
    });
    calls.then_some(named)
}

/// Runs a process symbolically.
pub(crate) fn run(design: &Design, instance: InstanceId, p: &ir::Process) -> Outcome {
    let mut ex = Exec {
        design: Some((design, instance)),
        span: Some(p.span),
        clocked: p.events.iter().any(|e| e.edge != Edge::Any),
        ..Exec::default()
    };
    ex.stmt(&p.body);
    let (blk, nba) = (std::mem::take(&mut ex.blk), std::mem::take(&mut ex.nba));
    let mixed = |k: &Key| matches!(k, Key::Sig(_)) && nba.contains_key(k);
    let partial = ex.partial.get() || blk.keys().any(mixed);
    let mut keys: Vec<Key> = blk.keys().chain(nba.keys()).cloned().collect();
    keys.sort();
    keys.dedup();
    let mut values = Vec::new();
    for key in keys {
        let Key::Sig(sig) = key else { continue };
        let mut state = State::new();
        for s in held(&blk, &key) {
            let v = V::clone(&s.val);
            write_src(&mut state, key.clone(), s.lsb, s.width, v, s.src);
        }
        for s in held(&nba, &key) {
            let v = match blk.get(&key).filter(|_| s.val.holds()) {
                Some(segs) => filled(&s.val, sig, segs, s.lsb, s.width),
                None => V::clone(&s.val),
            };
            write_src(&mut state, key.clone(), s.lsb, s.width, v, s.src);
        }
        for s in held(&state, &key) {
            let v = match partial {
                true => kept(&s.val, sig, s.lsb, s.width),
                false => V::clone(&s.val),
            };
            let v = match ex.clocked && !partial {
                true => v,
                false => {
                    let mut paths = Paths {
                        all: ex.guarded || partial,
                        ..Paths::default()
                    };
                    paths.prune(&v)
                }
            };
            if v.is_cut() {
                let signal = design[sig.instance()].signals.get(sig.index());
                ex.unfollowed.extend(ex.span.zip(signal).map(|(at, s)| {
                    let name = &s.name;
                    let what = format!(
                        "value of '{name}' nests over {MAX_DEPTH} levels deep, part of it is unknown"
                    );
                    (at, what)
                }));
            }
            values.push((
                sig,
                Seg {
                    lsb: s.lsb,
                    width: s.width,
                    node: v,
                },
            ));
        }
    }
    drop((blk, nba));
    for (name, unknown) in ex.unset.take() {
        if unknown.is_part() {
            let name = declared_name(&name);
            let what = format!("the value that variable '{name}' has from before is unknown");
            ex.unfollowed.extend(ex.span.map(|at| (at, what)));
        }
    }
    Outcome {
        values,
        mem_writes: ex.mem,
        task_args: ex.tasks,
        reads: ex.reads,
        loops: ex.loops,
        unfollowed: ex.unfollowed,
    }
}

/// The name in the source of a local, which has a prefix in the body of a
/// task and a number when another one has its name.
fn declared_name(local: &str) -> &str {
    let own = local.rsplit('.').next().unwrap_or(local);
    own.split('#').next().unwrap_or(own)
}

/// Replaces what the branches of a value come down to by what `leaf` gives
/// for it and the bits of the variable, the lowest one and how many, that it
/// stands for.
struct Leaves<'a> {
    leaf: &'a dyn Fn(&V, u32, u32) -> Option<V>,
    done: HashMap<(V, u32, u32), V>,
}

impl Leaves<'_> {
    fn replace(&mut self, v: &V, lsb: u32, width: u32) -> V {
        if let Some(new) = (self.leaf)(v, lsb, width) {
            return new;
        }
        let inner =
            matches!(&**v, Node::Mux { .. } | Node::Slice { .. }) || concat_parts(v).is_some();
        if !inner {
            return V::clone(v);
        }
        let key = (V::clone(v), lsb, width);
        if let Some(new) = self.done.get(&key) {
            return V::clone(new);
        }
        let new = self.inside(v, lsb, width);
        self.done.insert(key, V::clone(&new));
        new
    }

    fn inside(&mut self, v: &V, lsb: u32, width: u32) -> V {
        let operands: Vec<V> = match &**v {
            Node::Mux {
                cond,
                then_value,
                else_value,
                ..
            } => vec![
                V::clone(cond),
                self.replace(then_value, lsb, width),
                self.replace(else_value, lsb, width),
            ],
            Node::Slice {
                base,
                lsb: from,
                width: own,
            } => {
                let Some(low) = lsb.checked_sub(*from) else {
                    return V::clone(v);
                };
                let total = base.width().unwrap_or(from.saturating_add(*own));
                let new = self.replace(base, low, total);
                if new.same(base) {
                    return V::clone(v);
                }
                return cut(new, *from, *own, total);
            }
            Node::Op { args, .. } => {
                let mut low = lsb;
                let mut parts: Vec<V> = Vec::new();
                for a in args.iter().rev() {
                    let Some(own) = a.width() else {
                        return V::clone(v);
                    };
                    // The parts of a concatenation have to say how wide
                    // they are, which `hold` does not.
                    let new = self.replace(a, low, own);
                    parts.push(match new.width() {
                        Some(_) => new,
                        None => V::clone(a),
                    });
                    low = low.saturating_add(own);
                }
                parts.reverse();
                parts
            }
            _ => return V::clone(v),
        };
        if operands.iter().zip(v.operands()).all(|(a, b)| a.same(b)) {
            return V::clone(v);
        }
        val(v.with_operands(operands))
    }
}

/// `v`, the value of bits `lsb..lsb + width` of `sig`, with `hold` on the
/// paths that leave these bits as they were.
fn kept(v: &V, sig: SignalId, lsb: u32, width: u32) -> V {
    let own = |v: &V, lsb: u32, width: u32| match &**v {
        Node::Signal {
            signal,
            lsb: l,
            width: w,
        } => *signal == sig && *l == lsb && *w >= width,
        _ => false,
    };
    let leaf = |v: &V, lsb: u32, width: u32| match &**v {
        Node::Unknown(args) => {
            let before = |a: &V| matches!(&**a, Node::Signal { signal, .. } if *signal == sig);
            args.iter().any(before).then(|| {
                let mut args: Vec<V> = args.iter().filter(|a| !before(a)).cloned().collect();
                args.push(val(Node::Hold));
                val(Node::Unknown(args))
            })
        }
        _ => own(v, lsb, width).then(|| val(Node::Hold)),
    };
    let done = HashMap::new();
    Leaves { leaf: &leaf, done }.replace(v, lsb, width)
}

/// `v`, which nonblocking assignments give to bits `lsb..lsb + width` of
/// `sig`, with what blocking ones gave them, `before`, on the paths without
/// any.
fn filled(v: &V, sig: SignalId, before: &[Piece], lsb: u32, width: u32) -> V {
    let own = |lsb, width| {
        val(Node::Signal {
            signal: sig,
            lsb,
            width,
        })
    };
    let old = |lsb, width| pieces(before, lsb, width, &own);
    let leaf = |v: &V, lsb: u32, width: u32| match &**v {
        Node::Hold => Some(old(lsb, width)),
        Node::Unknown(args) => {
            let holds = |a: &V| matches!(**a, Node::Hold);
            args.iter().any(holds).then(|| {
                let new = |a: &V| {
                    if holds(a) {
                        old(lsb, width)
                    } else {
                        V::clone(a)
                    }
                };
                val(Node::Unknown(args.iter().map(new).collect()))
            })
        }
        _ => None,
    };
    let done = HashMap::new();
    Leaves { leaf: &leaf, done }.replace(v, lsb, width)
}

/// How deep a stored value may nest: what follows it recurses. Past this it
/// becomes `Unknown` over the bit ranges it reads, which keeps its
/// dependencies, and over `hold` or a `z` constant when it has them.
pub(crate) const MAX_DEPTH: u32 = 1 << 16;

/// Most positions a write through run-time indexes is split into; past this
/// the variable becomes `Unknown` over its old value, the indexes and the
/// data.
const MAX_POSITIONS: usize = 64;

/// Bits of a signal: the lowest one and how many.
type Bits = (SignalId, u32, u32);

fn cap(v: V) -> V {
    if v.depth() <= MAX_DEPTH {
        return v;
    }
    too_deep(&[&v])
}

fn too_deep(vals: &[&V]) -> V {
    NodeRef::cut(unknown_over(vals))
}

/// `Unknown` over the bit ranges `vals` read, in the order a walk meets
/// them, then `hold` and the first `z` constant when they have them.
fn unknown_over(vals: &[&V]) -> Node {
    let mut args: Vec<V> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut parts: ByPart<()> = ByPart::default();
    let mut z = None;
    let mut open: Vec<&V> = vals.iter().rev().copied().collect();
    let mut read = |signal, lsb, width| {
        if seen.insert((signal, lsb, width)) {
            args.push(val(Node::Signal { signal, lsb, width }));
        }
    };
    while let Some(v) = open.pop() {
        match &**v {
            Node::Signal { signal, lsb, width } => read(*signal, *lsb, *width),
            Node::Const(c) if z.is_none() && v.has_z() => z = Some(c.clone()),
            _ if v.part().is_none_or(|p| parts.insert(p, ()).is_none()) => {
                if let Node::Dynamic { signal, .. } = &**v {
                    read(*signal, 0, u32::MAX);
                }
                open.extend(v.operands().rev());
            }
            _ => {}
        }
    }
    if vals.iter().any(|v| v.holds()) {
        args.push(val(Node::Hold));
    }
    args.extend(z.map(|z| val(Node::Const(z))));
    Node::Unknown(args)
}

/// The pieces that `state` has for a variable.
fn held<'s>(state: &'s State, key: &Key) -> &'s [Piece] {
    state.get(key).map_or(&[], |s| s.as_slice())
}

fn write(state: &mut State, key: Key, lsb: u32, width: u32, v: V) {
    write_src(state, key, lsb, width, v, width);
}

/// `write` of a value of `src` bits, which reads of the bits truncate.
fn write_src(state: &mut State, key: Key, lsb: u32, width: u32, v: V, src: u32) {
    let v = cap(v);
    let segs = Rc::make_mut(state.entry(key).or_default());
    let hi = lsb.saturating_add(width);
    // The pieces are in order and do not overlap.
    let from = segs.partition_point(|s| s.lsb.saturating_add(s.width) <= lsb);
    let to = from.max(segs.partition_point(|s| s.lsb < hi));
    let rest = |s: &Piece, lo: u32, hi: u32| Piece {
        lsb: lo,
        width: hi - lo,
        val: cut(V::clone(&s.val), lo - s.lsb, hi - lo, s.src),
        src: hi - lo,
    };
    let below = segs[from..to].first().filter(|s| s.lsb < lsb);
    let above = segs[from..to]
        .last()
        .map(|s| (s, s.lsb.saturating_add(s.width)));
    let below = below.map(|s| rest(s, s.lsb, lsb));
    let above = above.and_then(|(s, end)| (end > hi).then(|| rest(s, hi, end)));
    let new = Piece {
        lsb,
        width,
        val: v,
        src: src.max(width),
    };
    segs.splice(from..to, below.into_iter().chain([new]).chain(above));
}

/// The segment holding bits `lo..hi`, if any, and whether it is exactly
/// those bits.
fn covering(segs: &[Piece], lo: u32, hi: u32) -> Option<(usize, bool)> {
    let i = segs.partition_point(|s| s.lsb <= lo).checked_sub(1)?;
    let s = &segs[i];
    (s.lsb.saturating_add(s.width) >= hi).then_some((i, lo == s.lsb && hi - lo >= s.width))
}

/// Bits `lo..hi` and the width of their value: an untruncated value for a
/// whole segment.
fn bits(segs: &[Piece], lo: u32, hi: u32) -> Option<(V, u32)> {
    let (i, whole) = covering(segs, lo, hi)?;
    let s = &segs[i];
    Some(match whole {
        true => (V::clone(&s.val), s.src),
        false => (cut(V::clone(&s.val), lo - s.lsb, hi - lo, s.src), hi - lo),
    })
}

/// Bits `lsb..lsb + width` from segments, and from `missing` where there is
/// none.
fn pieces(segs: &[Piece], lsb: u32, width: u32, missing: &dyn Fn(u32, u32) -> V) -> V {
    let hi = lsb.saturating_add(width);
    let mut out = Vec::new();
    let mut pos = hi;
    for s in segs.iter().rev() {
        let s_hi = s.lsb.saturating_add(s.width);
        if s.lsb >= pos || s_hi <= lsb {
            continue;
        }
        let o_hi = s_hi.min(pos);
        let o_lo = s.lsb.max(lsb);
        if o_hi < pos {
            out.push(missing(o_hi, pos - o_hi));
        }
        let part = cut(V::clone(&s.val), o_lo - s.lsb, o_hi - o_lo, s.src);
        out.push(exact(part, o_hi - o_lo));
        pos = o_lo;
    }
    if pos > lsb {
        out.push(missing(lsb, pos - lsb));
    }
    match <[V; 1]>::try_from(out) {
        Ok([one]) => one,
        Err(args) => concat(args, width),
    }
}

/// Whether no value makes both conditions true: they compare the same value
/// with constants, of which none is in both.
fn exclusive(a: &V, b: &V) -> bool {
    fn labels<'v>(v: &'v V, out: &mut Vec<(&'v V, &'v LogicVec)>) -> bool {
        const LABELS: usize = 16;
        match &**v {
            Node::Op { op, args, .. } => match (&**op, args.as_slice()) {
                ("||", [x, y]) => labels(x, out) && labels(y, out),
                ("==", [x, c]) => match &**c {
                    Node::Const(c) if c.is_known() && out.len() < LABELS => {
                        out.push((x, c));
                        true
                    }
                    _ => false,
                },
                _ => false,
            },
            _ => false,
        }
    }
    let (mut x, mut y) = (Vec::new(), Vec::new());
    labels(a, &mut x)
        && labels(b, &mut y)
        && x.iter().all(|(v, c)| {
            let mut others = y.iter();
            others.all(|(w, d)| v.same(w) && c.width() == d.width() && c != d)
        })
}

/// Whether `v` is `x` when `cond` holds, by its conditions alone.
fn is_other(cond: &V, x: &V, v: &V) -> bool {
    const ARMS: usize = 64;
    let mut v = v;
    for _ in 0..ARMS {
        match &**v {
            Node::Mux {
                cond: c,
                else_value,
                ..
            } if exclusive(cond, c) => v = else_value,
            _ => break,
        }
    }
    v == x
}

/// `cond ? x : y`, capped like a written value.
fn mux(cond: &V, x: V, y: V, parallel: bool) -> V {
    // The arms of a `case` that leave a variable alone say nothing about it.
    if matches!(&*y, Node::Mux { .. }) && is_other(cond, &x, &y) {
        return y;
    }
    cap(val(Node::Mux {
        cond: V::clone(cond),
        then_value: x,
        else_value: y,
        parallel,
    }))
}

/// Most values `Paths` looks at.
const MAX_STEPS: usize = 1 << 14;

/// Values that the guards of a process may look at until each of them only
/// looks at `FEW_STEPS`.
const GUARD_STEPS: usize = 1 << 22;
const FEW_STEPS: usize = 1 << 8;

/// The conditions on the way to a value, which rule out some paths further
/// on: after `if (a) begin ...; disable b; end`, what follows runs under `!a`.
struct Paths {
    known: ByValue<bool>,
    /// The keys of `known` in the order they were learned.
    learned: Vec<V>,
    /// Those that say more once one of their sides is known: each `a || b`
    /// that is true and each `a && b` that is false.
    open: Vec<(V, bool)>,
    steps: usize,
    limit: usize,
    /// Drop every branch that cannot be reached, not only those that hold.
    all: bool,
}

impl Default for Paths {
    fn default() -> Paths {
        Paths {
            known: ByValue::default(),
            learned: Vec::new(),
            open: Vec::new(),
            steps: 0,
            limit: MAX_STEPS,
            all: false,
        }
    }
}

impl Paths {
    fn truth(&mut self, v: &V) -> Option<bool> {
        self.decide(v, &mut ByPart::default())
    }

    /// [`Paths::truth`], with the answers for the parts of a condition.
    fn decide(&mut self, v: &V, parts: &mut ByPart<Option<bool>>) -> Option<bool> {
        self.steps += 1;
        if let Some(b) = truth(v).or_else(|| self.known.get(v).copied()) {
            return Some(b);
        }
        let Node::Op { op, args, .. } = &**v else {
            return None;
        };
        if !matches!(&**op, "!" | "&&" | "||") {
            return None;
        }
        let part = v.part();
        if let Some(known) = part.and_then(|p| parts.get(&p)) {
            return *known;
        }
        let out = match args.as_slice() {
            [a] => self.decide(a, parts).map(|b| !b),
            [a, b] => {
                let decides = op == "||";
                match (self.decide(a, parts), self.decide(b, parts)) {
                    (Some(x), _) | (_, Some(x)) if x == decides => Some(x),
                    (Some(_), Some(_)) => Some(!decides),
                    _ => None,
                }
            }
            _ => None,
        };
        parts.extend(part.map(|p| (p, out)));
        out
    }

    fn learn(&mut self, v: &V, value: bool) {
        let mut open = vec![(v, value)];
        while let Some((v, value)) = open.pop() {
            if self.known.contains_key(v) {
                continue;
            }
            self.known.insert(V::clone(v), value);
            self.learned.push(V::clone(v));
            let Node::Op { op, args, .. } = &**v else {
                continue;
            };
            match (&**op, args.as_slice()) {
                ("!", [a]) => open.push((a, !value)),
                ("&&" | "||", [a, b]) if (op == "&&") == value => {
                    open.extend([(b, value), (a, value)]);
                }
                ("&&" | "||", [_, _]) => self.open.push((V::clone(v), value)),
                _ => {}
            }
        }
    }

    /// Adds what follows from `open`.
    fn conclude(&mut self) {
        let mut at = 0;
        while at < self.open.len() && self.steps < self.limit {
            let (v, value) = self.open[at].clone();
            at += 1;
            let Node::Op { args, .. } = &*v else { continue };
            let [a, b] = args.as_slice() else { continue };
            let rest = match (self.truth(a), self.truth(b)) {
                (Some(x), None) if x != value => b,
                (None, Some(x)) if x != value => a,
                _ => continue,
            };
            self.learn(rest, value);
            at = 0;
        }
    }

    /// Forgets all but the first `learned` and `open` values.
    fn forget(&mut self, learned: usize, open: usize) {
        for v in self.learned.drain(learned..) {
            self.known.remove(&v);
        }
        self.open.truncate(open);
    }

    /// `v` without the branches that cannot be reached.
    fn prune(&mut self, v: &V) -> V {
        self.steps += 1;
        if self.steps >= self.limit || !(self.all || v.holds()) {
            return V::clone(v);
        }
        match &**v {
            Node::Mux {
                cond,
                then_value,
                else_value,
                parallel,
            } => {
                let taken = match self.truth(cond) {
                    Some(true) => Some(then_value),
                    Some(false) => Some(else_value),
                    None => None,
                };
                if let Some(taken) = taken {
                    return exact(self.prune(taken), v.width().unwrap_or(0));
                }
                let mut under = |value: bool, branch: &V| {
                    let before = (self.learned.len(), self.open.len());
                    self.learn(cond, value);
                    self.conclude();
                    let v = self.prune(branch);
                    self.forget(before.0, before.1);
                    v
                };
                let (then, els) = (under(true, then_value), under(false, else_value));
                if then.same(then_value) && els.same(else_value) {
                    return V::clone(v);
                }
                if then == els {
                    return exact(then, v.width().unwrap_or(0));
                }
                val(Node::Mux {
                    cond: V::clone(cond),
                    then_value: then,
                    else_value: els,
                    parallel: *parallel,
                })
            }
            Node::Op {
                op,
                args,
                width,
                signed,
            } => {
                let pruned: Vec<V> = args.iter().map(|a| self.prune(a)).collect();
                if pruned.iter().zip(args).all(|(a, b)| a.same(b)) {
                    return V::clone(v);
                }
                val(Node::Op {
                    op: op.clone(),
                    args: replaced(op, args, pruned),
                    width: *width,
                    signed: *signed,
                })
            }
            Node::Slice { base, lsb, width } => {
                let pruned = self.prune(base);
                if pruned.same(base) {
                    return V::clone(v);
                }
                let total = base.width().unwrap_or(u32::MAX);
                exact(cut(pruned, *lsb, *width, total), *width)
            }
            _ => V::clone(v),
        }
    }
}

/// `v` without the branches that conditions around them exclude.
pub(crate) fn reachable(v: &NodeRef) -> NodeRef {
    let mut paths = Paths {
        all: true,
        ..Paths::default()
    };
    paths.prune(v)
}

/// Whether a condition only asks if a `break`, `continue`, `return` or
/// `disable` skips the statement.
fn is_guard(cond: &ir::Expr) -> bool {
    match &cond.kind {
        ExprKind::Unary(_, a) => is_guard(a),
        ExprKind::Binary(_, a, b) => is_guard(a) && is_guard(b),
        ExprKind::Local(name) => name.starts_with('$'),
        _ => false,
    }
}

/// Simplifies what `state` has and `before` has not for paths on which
/// `cond` holds. Without this a value that each iteration of a loop may set
/// before it ends the loop doubles every time. `spent` counts the values
/// that all guards of the process looked at.
fn assume(state: &mut State, before: &State, cond: &V, spent: &mut usize) {
    let mut paths = Paths {
        all: true,
        limit: match *spent < GUARD_STEPS {
            true => MAX_STEPS,
            false => FEW_STEPS,
        },
        ..Paths::default()
    };
    paths.learn(cond, true);
    paths.conclude();
    for (key, segs) in state {
        let old = before.get(key);
        if old.is_some_and(|o| Rc::ptr_eq(o, segs)) {
            continue;
        }
        for s in Rc::make_mut(segs) {
            let same = |o: &Piece| o.val.same(&s.val);
            if !old.into_iter().flat_map(|o| o.iter()).any(same) {
                paths.steps = 0;
                s.val = paths.prune(&s.val);
                *spent += paths.steps;
            }
        }
    }
}

/// Whether a value is 0 or 1.
fn is_bool(v: &V) -> bool {
    match &**v {
        Node::Const(c) => c.width() == 1,
        Node::Signal { width, .. } | Node::Slice { width, .. } => *width == 1,
        Node::Dynamic { width, .. } | Node::Select { width, .. } => *width == 1,
        Node::Op { op, width, .. } => *width == 1 && is_operator(op),
        _ => false,
    }
}

/// What `v` is the `!` of.
fn negated(v: &V) -> Option<&V> {
    match &**v {
        Node::Op { op, args, .. } if op == "!" => args.first(),
        _ => None,
    }
}

/// The operands of a chain of `||`.
fn alternatives(v: &V) -> Vec<V> {
    let mut out: Vec<V> = Vec::new();
    let mut found: ByValue<()> = ByValue::default();
    let mut parts: ByPart<()> = ByPart::default();
    let mut open = vec![v];
    while let Some(v) = open.pop() {
        match &**v {
            Node::Op { op, args, .. } if op == "||" => {
                if v.part().is_none_or(|p| parts.insert(p, ()).is_none()) {
                    open.extend(args.iter().rev());
                }
            }
            _ if truth(v) == Some(false) || found.insert(V::clone(v), ()).is_some() => {}
            _ => out.push(V::clone(v)),
        }
    }
    out
}

fn any_of(mut parts: Vec<V>) -> V {
    if parts.iter().any(|p| truth(p) == Some(true)) {
        return bit(true);
    }
    parts.retain(|p| truth(p) != Some(false));
    let join = |a, b| logic("||", vec![a, b]);
    parts.into_iter().reduce(join).unwrap_or_else(|| bit(false))
}

/// `cond ? x : y` for a flag of a `break`, `continue`, `return` or `disable`,
/// as the ways to set it.
fn flag_mux(cond: &V, x: Option<V>, y: Option<V>) -> V {
    let y = y.unwrap_or_else(|| bit(false));
    let x = x.unwrap_or_else(|| V::clone(&y));
    if !is_bool(cond) {
        return mux(cond, x, y, false);
    }
    let raised = truth(&x) == Some(true);
    let negated = negated(cond);
    if raised && negated.is_none() {
        return any_of(vec![y, V::clone(cond)]);
    }
    let (before, after) = (alternatives(&y), alternatives(&x));
    let set = |ways: &[V]| ways.iter().map(V::clone).collect::<HashSet<V>>();
    let (in_before, in_after) = (set(&before), set(&after));
    let kept = before.iter().all(|p| in_after.contains(p));
    let skipped = |a: &V| alternatives(a).iter().all(|p| in_before.contains(p));
    if (raised || kept) && negated.is_some_and(skipped) {
        return x;
    }
    let only = |a: &[V], b: &HashSet<V>| -> Vec<V> {
        let more = a.iter().filter(|p| !b.contains(p));
        more.map(V::clone).collect()
    };
    let when = |cond: V, ways: Vec<V>| match any_of(ways) {
        way if truth(&way) == Some(true) => cond,
        way => logic("&&", vec![cond, way]),
    };
    let (new, lost) = (only(&after, &in_before), only(&before, &in_after));
    let mut all = before;
    if !raised {
        all.retain(|p| in_after.contains(p));
    }
    if !new.is_empty() {
        all.push(when(V::clone(cond), new));
    }
    if !raised && !lost.is_empty() {
        all.push(when(not(V::clone(cond)), lost));
    }
    any_of(all)
}

/// `cond ? x : y` where `cond` asks whether a jump was taken before, or
/// whether none was. The value after a jump often tests the ways to jump one
/// after the other; then the value without a jump goes to the end of that
/// chain.
fn jump_mux(cond: &V, x: V, y: V) -> V {
    let (taken, jumped, not_jumped) = match negated(cond) {
        Some(taken) => (taken, &y, &x),
        None => (cond, &x, &y),
    };
    let ways = alternatives(taken);
    let mut open: HashSet<&V> = ways.iter().collect();
    let mut steps = Vec::new();
    let mut last = jumped;
    while let Node::Mux {
        cond: c,
        then_value,
        else_value,
        parallel: false,
    } = &**last
    {
        let opposite = negated(c).map_or_else(|| not(V::clone(c)), V::clone);
        if open.remove(c) {
            steps.push((V::clone(c), then_value));
            last = else_value;
        } else if open.remove(&opposite) {
            steps.push((opposite, else_value));
            last = then_value;
        } else {
            break;
        }
    }
    if steps.is_empty() || !ways.iter().all(is_bool) {
        return mux(cond, x, y, false);
    }
    let rest = ways.iter().filter(|w| open.contains(w)).map(V::clone);
    let rest: Vec<V> = rest.collect();
    let end = match rest.is_empty() {
        true => V::clone(not_jumped),
        false => mux(&any_of(rest), V::clone(last), V::clone(not_jumped), false),
    };
    let steps = steps.into_iter().rev();
    steps.fold(end, |after, (way, value)| {
        mux(&way, V::clone(value), after, false)
    })
}

/// How many pieces are the very same in the three lists before one differs.
fn unchanged<'p>(
    old: impl Iterator<Item = &'p Piece>,
    a: impl Iterator<Item = &'p Piece>,
    b: impl Iterator<Item = &'p Piece>,
) -> usize {
    let same = |s: &Piece, t: &Piece| {
        s.lsb == t.lsb && s.width == t.width && s.src == t.src && s.val.same(&t.val)
    };
    let all = old.zip(a).zip(b);
    all.take_while(|((o, a), b)| same(o, a) && same(o, b))
        .count()
}

/// Where the condition of two branches comes from.
#[derive(Clone, Copy, PartialEq)]
enum Branch {
    Plain,
    /// A `unique` statement.
    Parallel,
    /// Statements that a jump skips: whether none was taken.
    Guard,
    /// Statements after a `return`: whether it was taken.
    Returned,
}

impl Branch {
    fn of(qualifier: Qualifier) -> Branch {
        match qualifier {
            Qualifier::Unique | Qualifier::Unique0 => Branch::Parallel,
            _ => Branch::Plain,
        }
    }
}

/// Joins the states after the two branches of `cond`; bits a branch does
/// not assign keep the value from before the branch, or have the one that
/// `unset` gives for a variable, the lowest bit and the number of bits.
fn merge(
    cond: &V,
    pre: &State,
    mut a: State,
    mut b: State,
    branch: Branch,
    unset: &dyn Fn(&Key, u32, u32) -> V,
) -> State {
    let mut out = pre.clone();
    let changed = |(key, now): &(&Key, &Rc<Vec<Piece>>)| {
        let old = pre.get(*key);
        !old.is_some_and(|old| Rc::ptr_eq(old, now))
    };
    let mut keys: Vec<Key> = a
        .iter()
        .chain(&b)
        .filter(changed)
        .map(|(k, _)| k.clone())
        .collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let old = held(pre, &key);
        let (sa, sb) = (a.remove(&key), b.remove(&key));
        let sa = sa.as_ref().map_or(old, |s| s.as_slice());
        let sb = sb.as_ref().map_or(old, |s| s.as_slice());
        // The pieces at both ends that no branch changed stay as they are.
        let first = unchanged(old.iter(), sa.iter(), sb.iter());
        let rest = [old, sa, sb].map(|s| &s[first..]);
        let last = unchanged(
            rest[0].iter().rev(),
            rest[1].iter().rev(),
            rest[2].iter().rev(),
        );
        let [pre_segs, sa, sb] = rest.map(|s| &s[..s.len() - last]);
        if [pre_segs, sa, sb].iter().all(|s| s.is_empty()) {
            continue;
        }
        let mut bounds = Vec::new();
        for s in [pre_segs, sa, sb].into_iter().flatten() {
            bounds.push(s.lsb);
            bounds.push(s.lsb.saturating_add(s.width));
        }
        bounds.sort_unstable();
        bounds.dedup();
        let before = |lo: u32, hi: u32| bits(pre_segs, lo, hi);
        let mut segs = old[..first].to_vec();
        for w in bounds.windows(2) {
            let (lo, hi) = (w[0], w[1]);
            let na = bits(sa, lo, hi).or_else(|| before(lo, hi));
            let nb = bits(sb, lo, hi).or_else(|| before(lo, hi));
            let src = [&na, &nb]
                .into_iter()
                .flatten()
                .fold(hi - lo, |w, (_, n)| w.max(*n));
            let (na, nb) = (na.map(|(v, _)| v), nb.map(|(v, _)| v));
            let v = match (na, nb) {
                (None, None) => continue,
                (Some(x), Some(y)) if x == y => x,
                (x, y) if matches!(&key, Key::Local(n) if n.starts_with('$')) => {
                    flag_mux(cond, x, y)
                }
                (x, y) => {
                    let unset = || unset(&key, lo, hi - lo);
                    let (x, y) = (x.unwrap_or_else(unset), y.unwrap_or_else(unset));
                    // An unknown value has no width, so the other one shows it.
                    let shown = |v: &V, other: &V| match (&key, other.width()) {
                        (Key::Local(_), None) => exact(V::clone(v), hi - lo),
                        _ => V::clone(v),
                    };
                    let (x, y) = (shown(&x, &y), shown(&y, &x));
                    match branch {
                        Branch::Guard | Branch::Returned => jump_mux(cond, x, y),
                        _ => mux(cond, x, y, branch == Branch::Parallel),
                    }
                }
            };
            segs.push(Piece {
                lsb: lo,
                width: hi - lo,
                val: v,
                src,
            });
        }
        segs.extend_from_slice(&old[old.len() - last..]);
        out.insert(key, Rc::new(segs));
    }
    out
}

/// The targets of the blocking assignments in `s`.
fn assigned<'s>(s: &'s Stmt, out: &mut Vec<&'s ir::Expr>) {
    match s {
        Stmt::Assign { lhs, blocking, .. } => {
            if *blocking {
                out.extend(lhs);
            }
        }
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            assigned(then_branch, out);
            if let Some(s) = else_branch {
                assigned(s, out);
            }
        }
        Stmt::Case { items, default, .. } => {
            for i in items {
                assigned(&i.body, out);
            }
            if let Some(s) = default {
                assigned(s, out);
            }
        }
        Stmt::Block(v) => v.iter().for_each(|s| assigned(s, out)),
        Stmt::Loop { body, .. } => assigned(body, out),
        _ => {}
    }
}

/// The pieces of `after` that are not in `before`.
fn fresh(before: &State, after: &State) -> Vec<(Key, Piece)> {
    let mut out = Vec::new();
    for (key, segs) in after {
        let old = before.get(key);
        for s in segs.iter() {
            let same = |o: &Piece| o.lsb == s.lsb && o.width == s.width && o.val.same(&s.val);
            if !old.into_iter().flat_map(|o| o.iter()).any(same) {
                out.push((key.clone(), s.clone()));
            }
        }
    }
    out
}

/// A target or operand behind run-time indexes: `width` bits from
/// `bias` plus `stride * index` for every index.
struct Place {
    key: Key,
    /// Width of the variable.
    total: u32,
    bias: i64,
    runs: Vec<Run>,
    /// Lowest bit selected within what the indexes select.
    inner: u32,
    /// Width of what the first index selects.
    word: u32,
    /// The bits the target can reach: those of the value the first index
    /// selects from (LRM 11.5.1).
    bounds: (i64, i64),
}

impl Place {
    /// Narrows the bounds to the `width` bits selected so far, whose position
    /// is known.
    fn narrow(&mut self, width: u32) {
        let (lo, hi) = self.bounds;
        let end = self.bias.saturating_add(i64::from(width));
        self.bounds = (lo.max(self.bias), hi.min(end));
    }
}

/// The part of `width` bits from `at` that is in `bounds`: its position, the
/// bits before it and its width.
fn visible(bounds: (i64, i64), at: i64, width: u32) -> Option<(u32, u32, u32)> {
    let start = at.max(bounds.0);
    let end = at.saturating_add(i64::from(width)).min(bounds.1);
    let part = u32::try_from(end.checked_sub(start)?).ok()?;
    let skipped = u32::try_from(start.checked_sub(at)?).ok()?;
    (part > 0).then_some((u32::try_from(start).ok()?, skipped, part))
}

/// A blocking assignment of a clocked process whose effect on what it reads
/// next depends on run-time indexes, and those after it to the same signal.
struct Written {
    sig: SignalId,
    runs: Vec<Run>,
    /// The lowest bit when all indexes are 0.
    at: i64,
    bounds: (i64, i64),
    width: u32,
    data: V,
    conds: Vec<V>,
}

#[derive(Clone)]
struct Run {
    index: V,
    /// Width of the index expression.
    width: u32,
    signed: bool,
    /// The values the index can have.
    values: Range,
    /// The lowest and the highest one that can select something.
    limits: (i64, i64),
    stride: i64,
    /// Where the bits it selects at index 0 start, when the indexes before
    /// it are 0 too, and how many it selects.
    bias: i64,
    size: u32,
}

/// Bits that a write can reach, and when it does.
struct Reached {
    /// The value each index has then.
    indexes: Vec<i64>,
    /// How far they move the bits.
    moved: i64,
    bounds: (i64, i64),
}

/// What `runs` can select inside `bounds`, from the lowest bits up; `None`
/// when that is in more than `MAX_POSITIONS` places.
fn reached(runs: &[Run], bounds: (i64, i64)) -> Option<Vec<Reached>> {
    let mut found = vec![Reached {
        indexes: Vec::new(),
        moved: 0,
        bounds,
    }];
    for run in runs {
        let mut next = Vec::new();
        for r in found {
            // The indexes whose bits end after the first bit in bounds and
            // start before the last one.
            let (start, (lo, hi)) = (run.bias + r.moved, r.bounds);
            let low = lo - i64::from(run.size) + 1 - start;
            let high = hi - 1 - start;
            let step = run.stride.saturating_abs().max(1);
            let down = run.stride < 0;
            let (from, to) = if down {
                (-high.div_euclid(step), (-low).div_euclid(step))
            } else {
                (-(-low).div_euclid(step), high.div_euclid(step))
            };
            let mut indexes = run.values.within(from, to);
            let in_order = || match down {
                true => indexes.next_back(),
                false => indexes.next(),
            };
            for k in std::iter::from_fn(in_order) {
                let moved = r.moved + k * run.stride;
                let at = run.bias + moved;
                let bounds = (lo.max(at), hi.min(at + i64::from(run.size)));
                if bounds.0 >= bounds.1 {
                    continue;
                }
                if next.len() == MAX_POSITIONS {
                    return None;
                }
                let mut indexes = r.indexes.clone();
                indexes.push(k);
                next.push(Reached {
                    indexes,
                    moved,
                    bounds,
                });
            }
        }
        found = next;
    }
    Some(found)
}

/// `old`, of `width` bits, with `new` in place of the `part` bits from `at`.
fn with_part(old: &V, width: u32, at: u32, new: V, part: u32) -> V {
    let end = at.saturating_add(part);
    if at == 0 && end >= width {
        return new;
    }
    let old = |lsb: u32, end: u32| {
        let v = cut(V::clone(old), lsb, end - lsb, width);
        (lsb < end).then(|| exact(v, end - lsb))
    };
    let parts = [
        old(end.min(width), width),
        Some(exact(new, part)),
        old(0, at),
    ];
    concat(parts.into_iter().flatten().collect(), width)
}

/// `new` where all of `conds` hold, `old` elsewhere.
fn under(conds: Vec<V>, new: V, old: V) -> V {
    let both = |a, b| fold(logic("&&", vec![a, b]));
    match conds.into_iter().reduce(both) {
        Some(cond) => fold(mux(&cond, new, old, false)),
        None => new,
    }
}

/// Whether the indexes of `runs` have the values in `reached`.
fn hit(runs: &[Run], reached: &Reached) -> V {
    let equal = runs.iter().zip(&reached.indexes).map(|(run, k)| {
        let k = LogicVec::from_i64(run.width.max(1), *k, run.signed);
        fold(val(Node::Op {
            op: "==".into(),
            args: vec![V::clone(&run.index), val(Node::Const(k))],
            width: 1,
            signed: run.signed,
        }))
    });
    let both = |a, b| fold(logic("&&", vec![a, b]));
    equal.reduce(both).unwrap_or_else(|| bit(true))
}

/// The lowest and the highest value of an index, without one that selects
/// nothing and stands for those outside a dimension, as in `i <= 3 ? i : 8`.
fn limits(index: &ir::Expr, selects: impl Fn(i64) -> bool) -> (i64, i64) {
    let all = |e: &ir::Expr| {
        let values = Range::of(e);
        (values.min, values.max)
    };
    let ExprKind::Cond(inside, own, past) = &index.kind else {
        return all(index);
    };
    let (mut low, mut high) = all(own);
    let ExprKind::Const(past) = &past.kind else {
        return all(index);
    };
    let mut open = vec![&**inside];
    while let Some(c) = open.pop() {
        let ExprKind::Binary(op, a, b) = &c.kind else {
            return all(index);
        };
        let bound = match &b.kind {
            ExprKind::Const(v) if a == own => v.to_i64(),
            _ => None,
        };
        match (op, bound) {
            (ir::BinaryOp::LogAnd, _) => open.extend([&**a, &**b]),
            (ir::BinaryOp::Ge, Some(v)) => low = low.max(v),
            (ir::BinaryOp::Le, Some(v)) => high = high.min(v),
            _ => return all(index),
        }
    }
    match past.to_i64() {
        Some(p) if !selects(p) => (low, high),
        _ => all(index),
    }
}

/// Most calls inside calls that are followed.
const MAX_NESTED: usize = 32;

/// A process that has run this many calls and statements of functions follows
/// no more calls.
const MAX_FOLLOWED: usize = if cfg!(fuzzing) { 1 << 12 } else { 1 << 18 };

/// The local that tells whether a function has returned.
const RETURNED: &str = "$return";

/// What a running function returns into.
#[derive(Clone)]
struct Frame {
    result: Key,
    width: u32,
}

#[derive(Default)]
struct Exec<'a> {
    /// The design and the instance the process is in.
    design: Option<(&'a Design, InstanceId)>,
    /// The process.
    span: Option<Span>,
    /// What the functions called so far read besides their arguments.
    outside: HashMap<String, Rc<Vec<Bits>>>,
    /// Whether the functions called so far call themselves.
    recursive: HashMap<String, bool>,
    /// The innermost function that runs; `blk` then has its variables.
    frame: Option<Frame>,
    /// What the process has assigned so far, while a function runs.
    process: Option<State>,
    /// How many functions run.
    nested: usize,
    /// How many calls and statements of functions were run.
    steps: usize,
    unfollowed: Vec<(Span, String)>,
    /// Whether the process runs on a clock edge.
    clocked: bool,
    /// Whether a `break`, `return` or the like skipped statements.
    guarded: bool,
    /// Whether a value has what a signal had before on paths that do not
    /// assign it.
    partial: Cell<bool>,
    /// The locals that were read before they had a value, and what stands
    /// for it.
    unset: RefCell<BTreeMap<String, V>>,
    /// Values looked at to simplify what runs under such a condition.
    guard_steps: usize,
    blk: State,
    nba: State,
    path: Vec<V>,
    mem: Vec<MemWrite>,
    written: Vec<Written>,
    tasks: Vec<V>,
    reads: BTreeSet<SignalId>,
    loops: Vec<Span>,
}

impl Exec<'_> {
    fn total(&self, sig: SignalId) -> u32 {
        self.design
            .map_or(0, |(d, _)| crate::dataflow::total_width(d, sig))
    }

    /// The bits of signals that function `name` reads by name, also through
    /// the functions it calls.
    fn outside(&mut self, name: &str) -> Rc<Vec<Bits>> {
        if let Some(found) = self.outside.get(name) {
            return Rc::clone(found);
        }
        let mut found: Vec<Bits> = Vec::new();
        let mut called = vec![name.to_string()];
        let mut next = 0;
        while let (Some(name), Some((design, inst))) = (called.get(next).cloned(), self.design) {
            next += 1;
            let functions = &design[inst].functions;
            let Some(f) = functions.iter().find(|f| f.name == name) else {
                continue;
            };
            exprs(&f.body, &mut |e| {
                let range = match &e.kind {
                    ExprKind::Signal { signal, lsb, .. } => (*signal, *lsb, e.width),
                    ExprKind::Dynamic { signal, .. } => (*signal, 0, self.total(*signal)),
                    ExprKind::Call(name, _) if !called.contains(name) => {
                        called.push(name.clone());
                        return;
                    }
                    _ => return,
                };
                if !found.contains(&range) {
                    found.push(range);
                }
            });
        }
        let found = Rc::new(found);
        self.outside.insert(name.to_string(), Rc::clone(&found));
        found
    }

    /// Whether function `f` calls itself, also through others.
    fn is_recursive(&mut self, f: &ir::Function) -> bool {
        if let Some(known) = self.recursive.get(&f.name) {
            return *known;
        }
        let mut called: Vec<String> = Vec::new();
        let mut next = 0;
        let mut body = Some(&f.body);
        while let (Some(b), Some((design, inst))) = (body, self.design) {
            exprs(b, &mut |e| match &e.kind {
                ExprKind::Call(name, _) if !called.contains(name) => called.push(name.clone()),
                _ => {}
            });
            body = None;
            while let (None, Some(name)) = (body, called.get(next)) {
                next += 1;
                let functions = &design[inst].functions;
                body = functions.iter().find(|f| f.name == *name).map(|f| &f.body);
            }
        }
        let recursive = called.contains(&f.name);
        self.recursive.insert(f.name.clone(), recursive);
        recursive
    }

    /// What function `name` returns for these arguments. `None` when it calls
    /// itself or is no function of the instance.
    fn call(&mut self, name: &str, args: &[ir::Expr], width: u32) -> Option<V> {
        let (design, inst) = self.design?;
        let f = design[inst].functions.iter().find(|f| f.name == name)?;
        let follow = !f.task && f.args.len() == args.len();
        if !follow
            || self.nested >= MAX_NESTED
            || self.steps >= MAX_FOLLOWED
            || self.is_recursive(f)
        {
            return None;
        }
        let mut locals = State::new();
        for (a, x) in f.args.iter().zip(args) {
            let v = self.assigned(x, a.width);
            let key = Key::Local(a.name.clone());
            write_src(&mut locals, key, 0, a.width, v, x.width.max(a.width));
        }
        let result = Key::Local(f.result.clone());
        let unset = val(Node::Const(LogicVec::xs(f.width)));
        write(&mut locals, result.clone(), 0, f.width, unset);
        let frame = Frame {
            result: result.clone(),
            width: f.width,
        };
        self.nested += 1;
        self.steps += 1;
        let outer = std::mem::replace(&mut self.blk, locals);
        let nba = std::mem::take(&mut self.nba);
        let frame = self.frame.replace(frame);
        let guarded = std::mem::replace(&mut self.guarded, false);
        // A function reads the signals as the process sees them now.
        let caller = match self.process {
            None => {
                self.process = Some(outer);
                None
            }
            Some(_) => Some(outer),
        };
        self.set_returned(false);
        self.stmt(&f.body);
        let mut v = self.read(&result, 0, f.width);
        if self.guarded {
            v = reachable(&v);
        }
        self.blk = match caller {
            Some(locals) => locals,
            None => self.process.take().unwrap_or_default(),
        };
        self.nba = nba;
        self.frame = frame;
        self.guarded = guarded;
        self.nested -= 1;
        Some(cut(v, 0, width, f.width))
    }

    fn set_returned(&mut self, returned: bool) {
        write(
            &mut self.blk,
            Key::Local(RETURNED.into()),
            0,
            1,
            bit(returned),
        );
    }

    /// Statements in order, of which those after a `return` do not run.
    fn block(&mut self, stmts: &[Stmt]) {
        for (i, s) in stmts.iter().enumerate() {
            self.stmt(s);
            let rest = &stmts[i + 1..];
            if self.frame.is_none() || rest.is_empty() {
                continue;
            }
            let returned = self.read(&Key::Local(RETURNED.into()), 0, 1);
            match truth(&returned) {
                Some(true) => return,
                Some(false) => {}
                None => {
                    self.guarded = true;
                    let going_on = not(V::clone(&returned));
                    return self.fork(
                        returned,
                        &|ex: &mut Exec| ex.set_returned(true),
                        &|ex: &mut Exec| {
                            ex.set_returned(false);
                            assume(&mut ex.blk, &State::new(), &going_on, &mut ex.guard_steps);
                            ex.block(rest);
                        },
                        Branch::Returned,
                    );
                }
            }
        }
    }

    /// The bits of a variable that the process, or the function that runs,
    /// has assigned.
    fn state(&self, key: &Key) -> &[Piece] {
        match key {
            Key::Sig(_) => held(self.process.as_ref().unwrap_or(&self.blk), key),
            Key::Local(_) => held(&self.blk, key),
        }
    }

    fn place(&mut self, e: &ir::Expr) -> Option<Place> {
        let at = |key, total, lsb: u32, width: u32| Place {
            key,
            total,
            bias: i64::from(lsb),
            runs: Vec::new(),
            inner: 0,
            word: 0,
            bounds: (i64::from(lsb), i64::from(lsb) + i64::from(width)),
        };
        let (base, index, stride, bias) = match &e.kind {
            ExprKind::Signal { signal, lsb, .. } => {
                let total = self.total(*signal);
                return Some(at(Key::Sig(*signal), total, *lsb, e.width));
            }
            ExprKind::Local(name) => {
                return Some(at(Key::Local(name.clone()), e.width, 0, e.width))
            }
            ExprKind::LocalBits { name, lsb, .. } => {
                let total = lsb.saturating_add(e.width);
                return Some(at(Key::Local(name.clone()), total, *lsb, e.width));
            }
            ExprKind::Slice { base, lsb, .. } => {
                let mut p = self.place(base)?;
                p.bias += i64::from(*lsb);
                p.inner = p.inner.saturating_add(*lsb);
                if p.runs.is_empty() {
                    p.narrow(e.width);
                }
                return Some(p);
            }
            ExprKind::Dynamic {
                signal,
                index,
                stride,
                bias,
                ..
            } => {
                let total = self.total(*signal);
                (at(Key::Sig(*signal), total, 0, total), index, stride, bias)
            }
            ExprKind::Select {
                base,
                index,
                stride,
                bias,
                ..
            } => (self.place(base)?, index, stride, bias),
            _ => return None,
        };
        let mut p = base;
        p.bias += bias;
        let selects = |k: i64| {
            let at = p.bias.saturating_add(k.saturating_mul(*stride));
            at < p.bounds.1 && at.saturating_add(i64::from(e.width)) > p.bounds.0
        };
        let run = Run {
            index: self.eval(index),
            width: index.width,
            signed: index.signed,
            values: Range::of(index),
            limits: limits(index, selects),
            stride: *stride,
            bias: p.bias,
            size: e.width,
        };
        if p.runs.is_empty() {
            p.word = e.width;
            p.inner = 0;
        }
        match position(&run.index, run.signed) {
            Some(k) if !p.runs.is_empty() || !self.clocked || matches!(p.key, Key::Local(_)) => {
                p.bias = p.bias.saturating_add(k.saturating_mul(*stride));
                if p.runs.is_empty() {
                    p.narrow(e.width);
                }
            }
            _ => p.runs.push(run),
        }
        Some(p)
    }

    /// Writes `width` bits at a place behind run-time indexes. In a clocked
    /// process that is a write to a memory; elsewhere the variable's value
    /// changes at every position the index can take.
    fn write_place(&mut self, p: Place, width: u32, v: V, src: u32, blocking: bool, span: Span) {
        let (key, runs) = (&p.key, p.runs.as_slice());
        if let (Key::Sig(sig), true, true) = (key, self.clocked, blocking) {
            if !runs.is_empty() || self.is_written(*sig) {
                self.written.push(Written {
                    sig: *sig,
                    runs: runs.to_vec(),
                    at: p.bias,
                    bounds: p.bounds,
                    width,
                    data: cut(V::clone(&v), 0, width, src),
                    conds: self.path.clone(),
                });
            }
        }
        if let (Key::Sig(sig), Some((first, inner)), true) = (key, runs.split_first(), self.clocked)
        {
            let (low, end) = p.bounds;
            let reach = |lsb: u32, width: u32| {
                let start = first.bias.saturating_add(lsb.into());
                let at = |k: i64| start.saturating_add(k.saturating_mul(first.stride));
                let (a, b) = (at(first.limits.0), at(first.limits.1));
                let width = i64::from(width);
                Reach {
                    low: low.max(a.min(b)),
                    end: end.min(a.max(b).saturating_add(width)),
                    first: start,
                    step: first.stride.saturating_abs(),
                    width,
                }
            };
            let memory = |lsb: u32, width: u32, data, conds| MemWrite {
                reach: reach(lsb, width),
                element: val(Node::Dynamic {
                    signal: *sig,
                    index: V::clone(&first.index),
                    signed: first.signed,
                    width,
                    stride: first.stride,
                    bias: first.bias.saturating_add(lsb.into()),
                }),
                sig: *sig,
                addr: V::clone(&first.index),
                lsb,
                width,
                data,
                conds,
                blocking,
            };
            if inner.is_empty() {
                let write = memory(p.inner, width, v, self.path.clone());
                return self.mem.push(write);
            }
            let word = (first.bias, first.bias + i64::from(p.word));
            let Some(places) = reached(inner, word) else {
                self.too_many_places(key, Some(span));
                let indexes = inner.iter().map(|r| V::clone(&r.index));
                let args = std::iter::once(v).chain(indexes).collect();
                let write = memory(0, p.word, val(Node::Unknown(args)), self.path.clone());
                return self.mem.push(write);
            };
            let v = cut(v, 0, width, src);
            for r in places {
                let at = p.bias + r.moved;
                let Some((_, skipped, part)) = visible(r.bounds, at, width) else {
                    continue;
                };
                let mut conds = self.path.clone();
                conds.push(hit(inner, &r));
                let at = u32::try_from(at.max(r.bounds.0) - word.0).unwrap_or(0);
                let data = cut(V::clone(&v), skipped, part, width);
                self.mem.push(memory(at, part, data, conds));
            }
            return;
        }
        if let (Key::Sig(sig), [], true) = (key, runs, self.clocked) {
            if let Ok(at) = u32::try_from(p.bias) {
                self.overwrite(*sig, at, width, blocking);
            }
        }
        let v = cut(v, 0, width, src);
        let write_to = |me: &mut Self, at: u32, w: u32, v: V| {
            let state = if blocking { &mut me.blk } else { &mut me.nba };
            write(state, key.clone(), at, w, v);
        };
        let Some(places) = reached(runs, p.bounds) else {
            self.too_many_places(key, Some(span));
            let old = self.pending(key, 0, p.total, blocking);
            let mut args = vec![old];
            args.extend(runs.iter().map(|r| V::clone(&r.index)));
            args.push(v);
            write_to(self, 0, p.total, val(Node::Unknown(args)));
            return;
        };
        for r in places {
            let Some((at, skipped, part)) = visible(r.bounds, p.bias + r.moved, width) else {
                continue;
            };
            let new = cut(V::clone(&v), skipped, part, width);
            let new = match runs {
                [] => new,
                _ => {
                    let old = self.pending(key, at, part, blocking);
                    mux(&hit(runs, &r), new, old, false)
                }
            };
            write_to(self, at, part, new);
        }
    }

    /// Notes that an assignment to bits `lsb..lsb + width` takes the place of
    /// earlier writes through a run-time index that stay inside them.
    fn overwrite(&mut self, sig: SignalId, lsb: u32, width: u32, blocking: bool) {
        let covered = |w: &MemWrite| {
            let (low, end) = (i64::from(lsb), i64::from(lsb) + i64::from(width));
            w.sig == sig && low <= w.reach.low && w.reach.end <= end && (w.blocking || !blocking)
        };
        let path = &self.path;
        self.mem.retain_mut(|w| {
            if !covered(w) {
                return true;
            }
            let same = w.conds.iter().zip(path).take_while(|(a, b)| a == b).count();
            let Some((first, rest)) = path[same..].split_first() else {
                return false;
            };
            let both = |a: V, b: &V| fold(logic("&&", vec![a, V::clone(b)]));
            let later = not(rest.iter().fold(V::clone(first), both));
            match truth(&later) {
                Some(runs) => runs,
                None => {
                    if !w.conds.contains(&later) {
                        w.conds.push(later);
                    }
                    true
                }
            }
        });
    }

    /// Makes unknown what a call that is not followed assigns: its outputs,
    /// and the signals that its body names.
    fn forget_assigned(&mut self, name: &str, args: &[ir::Expr], over: &[V]) {
        let Some((design, id)) = self.design else {
            return;
        };
        let functions = &design[id].functions;
        let Some(f) = functions.iter().find(|f| f.name == name) else {
            return;
        };
        let mut targets = Vec::new();
        assigned(&f.body, &mut targets);
        let named = targets.into_iter().filter_map(|e| self.extent(e));
        let named = named.filter(|(key, ..)| matches!(key, Key::Sig(_)));
        let outputs = f.args.iter().zip(args);
        let outputs = outputs.filter(|(a, _)| a.direction != Direction::In);
        let mut parts = Vec::new();
        for (_, e) in outputs {
            match &e.kind {
                ExprKind::Concat(items) => parts.extend(items),
                _ => parts.push(e),
            }
        }
        let outputs = parts.into_iter().filter_map(|e| self.extent(e));
        let changed: Vec<_> = named.chain(outputs).collect();
        for (key, lsb, width) in changed {
            let over: Vec<&V> = over.iter().collect();
            write(&mut self.blk, key, lsb, width, val(unknown_over(&over)));
        }
    }

    fn too_many_places(&mut self, key: &Key, span: Option<Span>) {
        let signal = |id: &SignalId| {
            let (design, _) = self.design?;
            let signal = design[id.instance()].signals.get(id.index())?;
            Some(signal.name.as_str())
        };
        let name = match key {
            Key::Sig(id) => signal(id).unwrap_or_default(),
            Key::Local(name) => declared_name(name),
        };
        let what = format!(
            "assignment can reach over {MAX_POSITIONS} places in '{name}', its value is unknown"
        );
        if !self.unfollowed.iter().any(|(_, known)| *known == what) {
            let at = span.or(self.span);
            self.unfollowed.extend(at.map(|at| (at, what)));
        }
    }

    /// The value bits have so far from this process: where it has not
    /// assigned them, the one from before, or `hold` for a nonblocking
    /// assignment.
    fn pending(&self, key: &Key, lsb: u32, width: u32, blocking: bool) -> V {
        match blocking {
            true => pieces(held(&self.blk, key), lsb, width, &|lsb, width| {
                self.left(key, lsb, width)
            }),
            false => pieces(held(&self.nba, key), lsb, width, &|_, _| val(Node::Hold)),
        }
    }

    /// The value of bits that a path does not assign.
    fn left(&self, key: &Key, lsb: u32, width: u32) -> V {
        if let Key::Sig(_) = key {
            self.partial.set(true);
        }
        self.before(key, lsb, width)
    }

    /// The value a variable has when the process, or the function that runs,
    /// starts.
    fn before(&self, key: &Key, lsb: u32, width: u32) -> V {
        let name = match key {
            Key::Sig(signal) => {
                return val(Node::Signal {
                    signal: *signal,
                    lsb,
                    width,
                })
            }
            Key::Local(name) => name,
        };
        let mut unset = self.unset.borrow_mut();
        let unknown = unset
            .entry(name.clone())
            .or_insert_with(|| val(Node::Unknown(Vec::new())));
        V::clone(unknown)
    }

    fn select(&mut self, e: &ir::Expr) -> V {
        let (stride, bias) = match &e.kind {
            ExprKind::Dynamic { stride, bias, .. } | ExprKind::Select { stride, bias, .. } => {
                (*stride, *bias)
            }
            _ => (0, 0),
        };
        let (from_index, base) = match &e.kind {
            ExprKind::Dynamic { index, .. } => (index, None),
            ExprKind::Select { base, index, .. } => (index, Some(base)),
            _ => return val(Node::Unknown(Vec::new())),
        };
        let base = base.map(|b| (self.eval(b), b.width));
        let signed = from_index.signed;
        let index = self.eval(from_index);
        let known = matches!(*index, Node::Const(_));
        let at = position(&index, signed).and_then(|k| k.checked_mul(stride)?.checked_add(bias));
        let (base, from) = match (base, &e.kind) {
            (Some(base), _) => base,
            (None, ExprKind::Dynamic { signal, .. }) => {
                self.reads.insert(*signal);
                let key = Key::Sig(*signal);
                if !known && self.state(&key).is_empty() {
                    let v = val(Node::Dynamic {
                        signal: *signal,
                        index: V::clone(&index),
                        signed,
                        width: e.width,
                        stride,
                        bias,
                    });
                    let total = i64::from(self.total(*signal));
                    let selects = |k: i64| {
                        let at = bias.saturating_add(k.saturating_mul(stride));
                        at < total && at.saturating_add(i64::from(e.width)) > 0
                    };
                    let run = Run {
                        index: V::clone(&index),
                        width: from_index.width,
                        signed,
                        values: Range::of(from_index),
                        limits: limits(from_index, selects),
                        stride,
                        bias,
                        size: e.width,
                    };
                    if let Some(v) = self.written_element(*signal, &run, v) {
                        return v;
                    }
                }
                let total = self.total(*signal);
                let inside = at.and_then(|at| u32::try_from(at).ok());
                match inside.filter(|at| at.saturating_add(e.width) <= total) {
                    Some(at) if self.is_written(*signal) => return self.read(&key, at, e.width),
                    _ => (self.read(&key, 0, total), total),
                }
            }
            _ => return val(Node::Unknown(Vec::new())),
        };
        if known {
            return part_of(base, at, e.width, from);
        }
        val(Node::Select {
            base,
            index,
            signed,
            width: e.width,
            stride,
            bias,
        })
    }

    fn eval(&mut self, e: &ir::Expr) -> V {
        self.eval_in(e, e.width, e.signed)
    }

    /// `e` as an operand of `width` bits, or its own when it has more, and
    /// of signedness `signed` (LRM 11.6.1, 11.8.2). Only operands of
    /// operators stay narrower than that.
    fn eval_in(&mut self, e: &ir::Expr, width: u32, signed: bool) -> V {
        let v = self.eval_any(e, width.max(e.width), signed);
        match signed {
            true => exact(v, e.width),
            false => v,
        }
    }

    fn eval_any(&mut self, e: &ir::Expr, width: u32, signed: bool) -> V {
        match &e.kind {
            ExprKind::Const(v) => val(Node::Const(v.clone())),
            ExprKind::Signal {
                signal: sig, lsb, ..
            } => {
                self.reads.insert(*sig);
                self.read(&Key::Sig(*sig), *lsb, e.width)
            }
            ExprKind::Dynamic { .. } | ExprKind::Select { .. } => self.select(e),
            ExprKind::Slice { base, lsb, .. } => {
                let v = self.eval(base);
                cut(v, *lsb, e.width, base.width)
            }
            ExprKind::Local(n) => self.read(&Key::Local(n.clone()), 0, e.width),
            ExprKind::LocalBits { name, lsb, .. } => {
                self.read(&Key::Local(name.clone()), *lsb, e.width)
            }
            ExprKind::Unary(op, a) => {
                use ir::UnaryOp as U;
                let value = matches!(op, U::Plus | U::Neg | U::Not);
                let (a, width) = match value {
                    true => (self.eval_in(a, width, signed), width),
                    false => (exact(self.eval(a), a.width), 1),
                };
                fold(val(Node::Op {
                    op: op.as_str().into(),
                    args: vec![a],
                    width,
                    signed: signed && value,
                }))
            }
            ExprKind::Binary(op, a, b) => {
                use ir::BinaryOp as B;
                let (args, width, signed) = match op {
                    B::Shl | B::Shr | B::AShl | B::AShr => {
                        let a = self.eval_in(a, width, signed);
                        (vec![a, self.eval(b)], width, signed)
                    }
                    B::LogAnd | B::LogOr | B::Implies | B::Iff => {
                        (vec![self.eval(a), self.eval(b)], 1, false)
                    }
                    B::Pow => {
                        let a = self.eval_in(a, width, signed);
                        (vec![a, exponent(self.eval(b), b.signed)], width, signed)
                    }
                    B::Eq
                    | B::Ne
                    | B::CaseEq
                    | B::CaseNe
                    | B::WildEq
                    | B::WildNe
                    | B::Lt
                    | B::Le
                    | B::Gt
                    | B::Ge => {
                        let signed = a.signed && b.signed;
                        let w = a.width.max(b.width);
                        let args = vec![self.eval_in(a, w, signed), self.eval_in(b, w, signed)];
                        (args, 1, signed)
                    }
                    _ => {
                        let a = self.eval_in(a, width, signed);
                        (vec![a, self.eval_in(b, width, signed)], width, signed)
                    }
                };
                fold(val(Node::Op {
                    op: op.as_str().into(),
                    args,
                    width,
                    signed,
                }))
            }
            ExprKind::Cond(c, a, b) => {
                let c = self.eval(c);
                let mut branch = |x: &ir::Expr| {
                    let v = self.eval_in(x, width, signed);
                    extend_leaf(v, x, width, signed)
                };
                match truth(&c) {
                    Some(true) => branch(a),
                    Some(false) => branch(b),
                    None => {
                        let then = branch(a);
                        let els = branch(b);
                        val(Node::Mux {
                            cond: c,
                            then_value: then,
                            else_value: els,
                            parallel: false,
                        })
                    }
                }
            }
            ExprKind::Concat(v) => {
                let parts = v.iter().map(|x| exact(self.eval(x), x.width));
                concat(parts.collect(), e.width)
            }
            ExprKind::Replicate(n, x) => val(Node::Op {
                op: format!("{{{n}{{}}}}").into(),
                args: vec![exact(self.eval(x), x.width)],
                width: e.width,
                signed: false,
            }),
            ExprKind::Call(name, args) => {
                if let Some(v) = self.call(name, args, e.width) {
                    return v;
                }
                let args = args.iter().map(|x| exact(self.eval(x), x.width));
                let mut args: Vec<V> = args.collect();
                if !name.starts_with('$') {
                    let known = self.design.is_none_or(|(design, inst)| {
                        design[inst].functions.iter().any(|f| f.name == *name)
                    });
                    if !known {
                        let what =
                            format!("call of '{name}' is not followed, what it reads is missing");
                        self.unfollowed.push((e.span, what));
                    }
                    for &(sig, lsb, width) in self.outside(name).iter() {
                        self.reads.insert(sig);
                        args.push(self.read(&Key::Sig(sig), lsb, width));
                    }
                }
                val(Node::Op {
                    op: name.to_string().into(),
                    args,
                    width: e.width,
                    signed: e.signed,
                })
            }
            ExprKind::Opaque(v) => val(Node::Unknown(v.iter().map(|x| self.eval(x)).collect())),
            _ => {
                let reads = e.signals();
                self.reads.extend(reads.iter().copied());
                val(Node::Unknown(
                    reads
                        .into_iter()
                        .map(|sig| {
                            val(Node::Signal {
                                signal: sig,
                                lsb: 0,
                                width: u32::MAX,
                            })
                        })
                        .collect(),
                ))
            }
        }
    }

    /// Bits of a variable as the process sees them now: blocking writes so
    /// far, the value at process start elsewhere.
    fn read(&mut self, key: &Key, lsb: u32, width: u32) -> V {
        let v = pieces(self.state(key), lsb, width, &|lsb, width| {
            self.before(key, lsb, width)
        });
        match key {
            Key::Sig(sig) if self.is_written(*sig) => self.written_bits(*sig, lsb, width, v),
            _ => v,
        }
    }

    fn is_written(&self, sig: SignalId) -> bool {
        self.written.iter().any(|w| w.sig == sig)
    }

    /// The condition for an earlier assignment to have run here, `None` when
    /// it cannot have.
    fn has_run(&self, w: &Written) -> Option<Vec<V>> {
        let known = |c: &V| self.path.contains(c);
        if w.conds.iter().any(|c| known(&not(V::clone(c)))) {
            return None;
        }
        Some(w.conds.iter().filter(|c| !known(c)).cloned().collect())
    }

    /// `v`, the bits `lsb..lsb + width` of a signal, with what assignments
    /// through run-time indexes, and those after them, changed.
    fn written_bits(&mut self, sig: SignalId, lsb: u32, width: u32, v: V) -> V {
        let end = i64::from(lsb) + i64::from(width);
        let key = Key::Sig(sig);
        let mut now = State::new();
        write(&mut now, key.clone(), lsb, width, v);
        let bits = |now: &State, lsb, width| {
            let missing = |_, w| val(Node::Const(LogicVec::xs(w)));
            pieces(held(now, &key), lsb, width, &missing)
        };
        let mut lost = false;
        for w in self.written.iter().filter(|w| w.sig == sig) {
            let Some(conds) = self.has_run(w) else {
                continue;
            };
            let bounds = (w.bounds.0.max(lsb.into()), w.bounds.1.min(end));
            let Some(places) = reached(&w.runs, bounds) else {
                lost = true;
                let indexes = w.runs.iter().map(|r| V::clone(&r.index));
                let old = bits(&now, lsb, width);
                let args = [old, V::clone(&w.data)].into_iter().chain(indexes);
                let v = val(Node::Unknown(args.chain(conds).collect()));
                write(&mut now, key.clone(), lsb, width, v);
                continue;
            };
            for r in places {
                let Some((at, skipped, part)) = visible(r.bounds, w.at + r.moved, w.width) else {
                    continue;
                };
                let data = cut(V::clone(&w.data), skipped, part, w.width);
                let mut conds = conds.clone();
                conds.extend((!w.runs.is_empty()).then(|| hit(&w.runs, &r)));
                let new = under(conds, data, bits(&now, at, part));
                write(&mut now, key.clone(), at, part, new);
            }
        }
        let v = bits(&now, lsb, width);
        if lost {
            self.too_many_places(&key, None);
        }
        v
    }

    /// `v`, the bits of a signal that the run-time index `read` selects, with
    /// what assignments through others changed. `None` when it takes the
    /// value of every index to tell.
    fn written_element(&self, sig: SignalId, read: &Run, v: V) -> Option<V> {
        let mut v = v;
        for w in self.written.iter().filter(|w| w.sig == sig) {
            let Some(mut conds) = self.has_run(w) else {
                continue;
            };
            let [run] = w.runs.as_slice() else {
                return None;
            };
            let end = |at: i64, width: u32| at + i64::from(width);
            let (from, to) = (w.at, end(w.at, w.width));
            let (low, high) = (read.bias, end(read.bias, read.size));
            let apart = to.max(high) - from.min(low) <= run.stride.saturating_abs();
            if run.stride != read.stride || run.signed != read.signed || !apart {
                return None;
            }
            let (start, stop) = (from.max(low), to.min(high));
            if start >= stop {
                continue;
            }
            let offset = |at: i64, from: i64| u32::try_from(at - from).ok();
            let part = offset(stop, start)?;
            let data = cut(V::clone(&w.data), offset(start, from)?, part, w.width);
            let new = with_part(&v, read.size, offset(start, low)?, data, part);
            if run.index != read.index {
                conds.push(fold(val(Node::Op {
                    op: "==".into(),
                    args: vec![V::clone(&run.index), V::clone(&read.index)],
                    width: 1,
                    signed: run.signed,
                })));
            }
            v = under(conds, new, v);
        }
        Some(v)
    }

    /// The value of `e` where it is assigned to `width` bits.
    fn assigned(&mut self, e: &ir::Expr, width: u32) -> V {
        let v = self.eval_in(e, width, e.signed);
        extend_leaf(v, e, width, e.signed)
    }

    fn assign(&mut self, lhs: &[ir::Expr], rhs: &ir::Expr, blocking: bool) {
        let total: u32 = lhs.iter().map(|t| t.width).fold(0, u32::saturating_add);
        let v = self.assigned(rhs, total);
        // Every index is evaluated before any target changes.
        let placed = |me: &mut Self, t: &ir::Expr| match t.kind {
            ExprKind::Dynamic { .. } | ExprKind::Select { .. } | ExprKind::Slice { .. } => {
                me.place(t)
            }
            _ => None,
        };
        let mut places: Vec<Option<Place>> = lhs.iter().map(|t| placed(self, t)).collect();
        places.reverse();
        let mut top = total;
        for t in lhs {
            let place = places.pop().flatten();
            let w = t.width;
            let lo = top.saturating_sub(w);
            top = lo;
            let (part, src) = if lhs.len() == 1 {
                (V::clone(&v), rhs.width.max(w))
            } else {
                (cut(V::clone(&v), lo, w, total), w)
            };
            if let (true, ExprKind::Signal { signal, .. }) = (blocking, &t.kind) {
                if self.is_written(*signal) {
                    if let Some(p) = self.place(t) {
                        self.write_place(p, w, part, src, blocking, t.span);
                    }
                    continue;
                }
            }
            if let ExprKind::Signal { signal, lsb, .. } = &t.kind {
                self.overwrite(*signal, *lsb, w, blocking);
            }
            let state = if blocking {
                &mut self.blk
            } else {
                &mut self.nba
            };
            match &t.kind {
                ExprKind::Signal {
                    signal: sig, lsb, ..
                } => write_src(state, Key::Sig(*sig), *lsb, w, part, src),
                ExprKind::Local(n) => write_src(state, Key::Local(n.clone()), 0, w, part, src),
                ExprKind::LocalBits { name, lsb, .. } => {
                    write_src(state, Key::Local(name.clone()), *lsb, w, part, src)
                }
                ExprKind::Dynamic { .. } | ExprKind::Select { .. } | ExprKind::Slice { .. } => {
                    if let Some(p) = place {
                        self.write_place(p, w, part, src, blocking, t.span);
                    }
                }
                ExprKind::Const(_) => {}
                _ => {
                    let what = "assignment target is not followed, it has no driver";
                    self.unfollowed.push((t.span, what.into()));
                }
            }
        }
    }

    fn fork(&mut self, cond: V, then: &dyn Fn(&mut Exec), els: &dyn Fn(&mut Exec), branch: Branch) {
        match truth(&cond) {
            Some(true) => return then(self),
            Some(false) => return els(self),
            None => {}
        }
        let pre_b = self.blk.clone();
        let pre_n = self.nba.clone();
        self.path.push(V::clone(&cond));
        then(self);
        self.path.pop();
        let mut tb = std::mem::replace(&mut self.blk, pre_b.clone());
        let mut tn = std::mem::replace(&mut self.nba, pre_n.clone());
        if branch == Branch::Guard {
            self.guarded = true;
            assume(&mut tb, &pre_b, &cond, &mut self.guard_steps);
            assume(&mut tn, &pre_n, &cond, &mut self.guard_steps);
        }
        self.path.push(not(V::clone(&cond)));
        els(self);
        self.path.pop();
        let eb = std::mem::take(&mut self.blk);
        let en = std::mem::take(&mut self.nba);
        let left = |key: &Key, lsb, width| self.left(key, lsb, width);
        self.blk = merge(&cond, &pre_b, tb, eb, branch, &left);
        let hold = |_: &Key, _, _| val(Node::Hold);
        self.nba = merge(&cond, &pre_n, tn, en, branch, &hold);
    }

    /// An `if` with the ones in its `else` branches; with `full` one of the
    /// conditions holds, so the last one is not tested.
    fn if_chain(&mut self, s: &Stmt, full: bool) {
        let Stmt::If {
            cond,
            then_branch: then,
            else_branch: els,
            qualifier,
            ..
        } = s
        else {
            return self.stmt(s);
        };
        let full = full || (!self.clocked && declared_full(*qualifier, els.as_deref()));
        let c = self.eval(cond);
        if full && els.is_none() {
            return self.stmt(then);
        }
        let branch = match is_guard(cond) {
            true => Branch::Guard,
            false => Branch::of(*qualifier),
        };
        self.fork(
            c,
            &|ex: &mut Exec| ex.stmt(then),
            &|ex: &mut Exec| {
                if let Some(e) = els {
                    ex.if_chain(e, full);
                }
            },
            branch,
        );
    }

    fn case_chain(&mut self, sel: &Selector, items: &[CaseItem], default: Option<&Stmt>) {
        let Some((first, rest)) = items.split_first() else {
            if let Some(d) = default {
                self.stmt(d);
            }
            return;
        };
        if rest.is_empty() && default.is_none() && sel.complete {
            return self.stmt(&first.body);
        }
        let labels = first.labels.iter();
        let labels: Vec<V> = labels
            .map(|l| self.eval_in(l, sel.width, sel.signed))
            .collect();
        let matches = |op: &'static str, label: V| {
            fold(val(Node::Op {
                op: op.into(),
                args: vec![V::clone(&sel.value), label],
                width: 1,
                signed: sel.signed,
            }))
        };
        let unknown = |v: &LogicVec| !v.is_known();
        let never = || val(Node::Const(LogicVec::zeros(1)));
        let mut conds = labels.into_iter().map(|l| match (sel.kind, &*l) {
            (CaseKind::Casez | CaseKind::Casex, _)
                if constant(&sel.value).is_some_and(|v| unknown(&v)) =>
            {
                // LRM 12.5.1: a z, for casex also an x, of the selector
                // matches every value.
                let wild = |b: Bit| b == Bit::Z || sel.kind == CaseKind::Casex && b == Bit::X;
                let v = constant(&sel.value).unwrap_or_else(|| LogicVec::zeros(1));
                if (0..v.width()).any(|i| !v.get(i).is_known() && !wild(v.get(i))) {
                    return never();
                }
                match constant(&l) {
                    Some(l) => {
                        let same = |i: u32| {
                            let (a, b) = (v.get(i), l.get(i));
                            wild(a) || wild(b) || a == b
                        };
                        let hit = (0..v.width()).all(same);
                        val(Node::Const(LogicVec::from_u64(1, u64::from(hit), false)))
                    }
                    None => fold(val(Node::Op {
                        op: "==?".into(),
                        args: vec![l, V::clone(&sel.value)],
                        width: 1,
                        signed: sel.signed,
                    })),
                }
            }
            // The values of signals are 0 and 1.
            (CaseKind::Case, Node::Const(v)) if unknown(v) => match constant(&sel.value) {
                Some(s) => {
                    let same =
                        s.width() == v.width() && (0..s.width()).all(|i| s.get(i) == v.get(i));
                    val(Node::Const(LogicVec::from_u64(1, u64::from(same), false)))
                }
                None => never(),
            },
            // LRM 12.5.1: an x in a label of a casez only matches an x.
            (CaseKind::Casez, Node::Const(v)) if (0..v.width()).any(|i| v.get(i) == Bit::X) => {
                val(Node::Const(LogicVec::zeros(1)))
            }
            (CaseKind::Case, _) => matches("==", l),
            // A label without wildcards.
            (_, Node::Const(v)) if v.is_known() => matches("==", l),
            _ => matches("==?", l),
        });
        let Some(c0) = conds.next() else {
            self.case_chain(sel, rest, default);
            return;
        };
        let cond = fold(conds.fold(c0, |acc, c| logic("||", vec![acc, c])));
        self.fork(
            cond,
            &|ex: &mut Exec| ex.stmt(&first.body),
            &|ex: &mut Exec| ex.case_chain(sel, rest, default),
            sel.branch,
        );
    }

    /// Runs the body of a loop for an unknown number of iterations: what it
    /// assigns becomes `Unknown` over all that any iteration reads.
    fn any_iterations(&mut self, body: &Stmt) {
        let before = (self.blk.clone(), self.nba.clone());
        let mut targets = Vec::new();
        assigned(body, &mut targets);
        for e in targets {
            let Some((key, lsb, width)) = self.extent(e) else {
                continue;
            };
            let segs = held(&before.0, &key).iter();
            let old: Vec<&V> = segs.map(|s| &s.val).collect();
            write(&mut self.blk, key, lsb, width, val(unknown_over(&old)));
        }
        let start = (self.blk.clone(), self.nba.clone());
        self.stmt(body);
        let after = (
            std::mem::replace(&mut self.blk, before.0),
            std::mem::replace(&mut self.nba, before.1),
        );
        let blk = fresh(&start.0, &after.0);
        let nba = fresh(&start.1, &after.1);
        let vals: Vec<&V> = blk.iter().chain(&nba).map(|(_, s)| &s.val).collect();
        let unknown = match unknown_over(&vals) {
            Node::Unknown(args) => {
                let kept = args.into_iter().filter(|a| !matches!(**a, Node::Hold));
                val(Node::Unknown(kept.collect()))
            }
            _ => return,
        };
        for (state, pieces) in [(&mut self.blk, blk), (&mut self.nba, nba)] {
            for (key, s) in pieces {
                write(state, key, s.lsb, s.width, V::clone(&unknown));
            }
        }
    }

    /// The bits of a variable that an assignment to `e` can change.
    fn extent(&self, e: &ir::Expr) -> Option<(Key, u32, u32)> {
        match &e.kind {
            ExprKind::Signal { signal, lsb, .. } => Some((Key::Sig(*signal), *lsb, e.width)),
            ExprKind::Local(name) => Some((Key::Local(name.clone()), 0, e.width)),
            ExprKind::LocalBits { name, lsb, .. } => {
                Some((Key::Local(name.clone()), *lsb, e.width))
            }
            ExprKind::Dynamic { signal, .. } => Some((Key::Sig(*signal), 0, self.total(*signal))),
            ExprKind::Slice { base, .. } | ExprKind::Select { base, .. } => self.extent(base),
            _ => None,
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        self.steps += usize::from(self.frame.is_some());
        match s {
            Stmt::Assign {
                lhs, rhs, blocking, ..
            } => self.assign(lhs, rhs, *blocking),
            Stmt::If { .. } => self.if_chain(s, false),
            Stmt::Case {
                selector: sel,
                items,
                default,
                kind,
                qualifier,
                full,
                ..
            } => {
                let labels: Vec<&ir::Expr> = items.iter().flat_map(|i| &i.labels).collect();
                let width = labels.iter().fold(sel.width, |w, l| w.max(l.width));
                let signed = sel.signed && labels.iter().all(|l| l.signed);
                let complete = default.is_none() && (*full || covers_all(sel, &labels, *kind));
                let sel = Selector {
                    value: self.eval_in(sel, width, signed),
                    width,
                    signed,
                    kind: *kind,
                    branch: Branch::of(*qualifier),
                    complete,
                };
                self.case_chain(&sel, items, default.as_deref());
            }
            Stmt::Block(v) => self.block(v),
            Stmt::Return(value) => {
                let Some(Frame { result, width }) = self.frame.clone() else {
                    return;
                };
                if let Some(e) = value {
                    let v = cut(self.assigned(e, width), 0, width, e.width.max(width));
                    write(&mut self.blk, result, 0, width, v);
                }
                self.set_returned(true);
            }
            Stmt::Loop { body, span, .. } => {
                self.loops.push(*span);
                self.any_iterations(body);
            }
            Stmt::Call(name, args) => {
                if !name.starts_with('$') {
                    let span = args.first().map(|a| a.span).or(self.span);
                    let what = match name.as_str() {
                        "disable" => "disable is not followed, the values ignore it".into(),
                        _ => {
                            format!("call of '{name}' is not followed, what it assigns is unknown")
                        }
                    };
                    self.unfollowed.extend(span.map(|s| (s, what)));
                }
                let values: Vec<V> = args.iter().map(|a| self.eval(a)).collect();
                self.forget_assigned(name, args, &values);
                self.tasks.extend(values);
            }
            _ => {}
        }
    }
}
