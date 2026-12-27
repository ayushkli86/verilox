// SPDX-License-Identifier: Apache-2.0
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::{self, Write};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::ops::Deref;
use std::sync::Arc;

use verilox_const::{Bit, LogicVec};
use verilox_elab::internal::{is_deep, logic_text, Tree};
use verilox_elab::ir::Expr;
use verilox_elab::{Design, SignalId, Ty};
use verilox_span::internal::on_large_stack;

use crate::exec::pure;
use crate::select::write_select;

/// A symbolic value: what a signal holds after a process runs, in terms of
/// the values signals had when it started.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Node {
    /// Constant.
    Const(LogicVec),
    /// Bits `lsb..lsb + width` of a signal as the process found it.
    #[non_exhaustive]
    Signal {
        /// The signal.
        signal: SignalId,
        /// Lowest bit.
        lsb: u32,
        /// Number of bits.
        width: u32,
    },
    /// Bits of a signal at a position known only at run time, such as a
    /// memory read.
    #[non_exhaustive]
    Dynamic {
        /// The signal.
        signal: SignalId,
        /// Position.
        index: NodeRef,
        /// Whether the position is a signed number of the width of `index`.
        signed: bool,
        /// Number of bits.
        width: u32,
        /// Bits between two positions, negative when a higher index is
        /// further down.
        stride: i64,
        /// Lowest bit at index 0.
        bias: i64,
    },
    /// Bits of a value at a position known only at run time.
    #[non_exhaustive]
    Select {
        /// The value.
        base: NodeRef,
        /// Position.
        index: NodeRef,
        /// Whether the position is a signed number of the width of `index`.
        signed: bool,
        /// Number of bits.
        width: u32,
        /// Bits between two positions, negative when a higher index is
        /// further down.
        stride: i64,
        /// Lowest bit at index 0.
        bias: i64,
    },
    /// Operator, function call or concatenation applied to operands.
    #[non_exhaustive]
    Op {
        /// Operator spelling (`&`, `==`, `{}`, `{4{}}`), or the function name.
        op: Cow<'static, str>,
        /// Operands; for a function, its arguments and then the signals it
        /// reads by name.
        args: Vec<NodeRef>,
        /// Number of bits of the result. Operands with fewer bits than the
        /// operator works on are extended, with their sign when `signed`.
        width: u32,
        /// Whether it works on signed numbers; for a comparison, whether it
        /// compares them. The exponent of `**` has a sign of its own: it is
        /// signed when it is a signed constant or a `$signed`.
        signed: bool,
    },
    /// Bits of another value.
    #[non_exhaustive]
    Slice {
        /// The value.
        base: NodeRef,
        /// Lowest bit.
        lsb: u32,
        /// Number of bits.
        width: u32,
    },
    /// `cond ? then : els`, from `?:`, `if` or `case`.
    #[non_exhaustive]
    Mux {
        /// Condition.
        cond: NodeRef,
        /// Value when true.
        then_value: NodeRef,
        /// Value when false.
        else_value: NodeRef,
        /// From a `unique` statement: the conditions exclude each other.
        parallel: bool,
    },
    /// The target keeps its previous value on this path.
    Hold,
    /// A value the analysis does not model; operands keep dependencies.
    Unknown(Vec<NodeRef>),
}

/// A [`Node`] that any number of values can have as a part. A copy is the
/// same node, not a new one, and it compares and hashes by what it holds
/// without a walk of all of it.
#[derive(Clone)]
pub struct NodeRef(Arc<Inner>);

struct Inner {
    node: Node,
    facts: Facts,
}

/// What is known of a value from its operands, without a walk of it.
#[derive(Clone, Copy)]
struct Facts {
    hash: u64,
    /// Nodes of the tree it stands for, in which a part that is used twice
    /// is there twice. Stops at the highest number.
    size: u32,
    depth: u32,
    /// Number of bits, `u32::MAX` when the value alone does not say.
    width: u32,
    holds: bool,
    has_z: bool,
    cut: bool,
}

/// How deep values may nest before they are walked on a large stack.
const SHALLOW: u32 = 256;

/// The largest value that is treated as the tree it stands for: parts that
/// larger ones use more than once are written and visited once.
pub(crate) const LARGE: u32 = 1 << 16;

/// A fast hasher for what values are made of.
#[derive(Default)]
pub(crate) struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        // The low bits only depend on the low bits of what was written.
        self.0.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, n: u8) {
        self.write_u64(n.into());
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(n.into());
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
}

impl Facts {
    fn of(node: &Node) -> Facts {
        let mut facts = Facts {
            hash: 0,
            size: 1,
            depth: 0,
            width: node.width().unwrap_or(u32::MAX),
            holds: matches!(node, Node::Hold),
            has_z: node.has_z(),
            cut: false,
        };
        let mut hash = Mix::default();
        node.hash_head(&mut hash);
        for n in node.operands() {
            let part = &n.0.facts;
            hash.write_u64(part.hash);
            facts.size = facts.size.saturating_add(part.size);
            facts.depth = facts.depth.max(part.depth.saturating_add(1));
            facts.holds |= part.holds;
            facts.cut |= part.cut;
        }
        facts.hash = hash.finish();
        facts
    }
}

impl From<Node> for NodeRef {
    fn from(node: Node) -> NodeRef {
        let facts = Facts::of(&node);
        NodeRef(Arc::new(Inner { node, facts }))
    }
}

impl From<&Expr> for NodeRef {
    /// The value of an expression outside a procedure, such as a port
    /// connection.
    fn from(expr: &Expr) -> NodeRef {
        match is_deep([Tree::Expr(expr)]) {
            true => on_large_stack(|| pure(expr)),
            false => pure(expr),
        }
    }
}

impl Deref for NodeRef {
    type Target = Node;

    fn deref(&self) -> &Node {
        &self.0.node
    }
}

impl fmt::Debug for NodeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Facts { size, depth, .. } = self.0.facts;
        match size > LARGE || depth > SHALLOW {
            true => write!(f, "<value of {size} nodes>"),
            false => self.0.node.fmt(f),
        }
    }
}

impl PartialEq for NodeRef {
    fn eq(&self, other: &NodeRef) -> bool {
        self.same(other) || (self.may_equal(other) && alike(self, other))
    }
}

impl Eq for NodeRef {}

impl Hash for NodeRef {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.0.facts.hash);
    }
}

/// Whether two values with the same facts are equal. Each pair of parts is
/// compared once, however often the values use it.
fn alike(a: &NodeRef, b: &NodeRef) -> bool {
    const FEW: u32 = 64;
    if a.0.facts.size <= FEW {
        return **a == **b;
    }
    let mut seen: HashMap<_, (), BuildHasherDefault<Mix>> = HashMap::default();
    let mut open = vec![(a, b)];
    while let Some((a, b)) = open.pop() {
        if a.same(b) || seen.insert((a.address(), b.address()), ()).is_some() {
            continue;
        }
        if !a.may_equal(b) || !a.same_head(b) {
            return false;
        }
        open.extend(a.operands().zip(b.operands()));
    }
    true
}

impl PartialEq for Node {
    fn eq(&self, other: &Node) -> bool {
        self.same_head(other) && self.operands().eq(other.operands())
    }
}

impl Eq for Node {}

impl Drop for Inner {
    /// Dropping the operands in place would recurse as deep as they nest.
    fn drop(&mut self) {
        if self.facts.depth <= SHALLOW {
            return;
        }
        let mut open = Vec::new();
        self.detach(&mut open);
        while let Some(NodeRef(part)) = open.pop() {
            if let Some(mut part) = Arc::into_inner(part) {
                part.detach(&mut open);
            }
        }
    }
}

impl Inner {
    /// Moves the operands that are deep themselves to `out`.
    fn detach(&mut self, out: &mut Vec<NodeRef>) {
        self.facts.depth = 0;
        let parts = std::mem::replace(&mut self.node, Node::Hold).into_operands();
        out.extend(parts.into_iter().filter(NodeRef::is_deep));
    }
}

impl NodeRef {
    /// Whether both are the same node, which makes them equal.
    pub(crate) fn same(&self, other: &NodeRef) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    fn address(&self) -> *const Node {
        &**self
    }

    /// Where the value is, when more than one other value may use it and it
    /// has operands: what a walk of it finds is worth remembering.
    pub(crate) fn part(&self) -> Option<*const Node> {
        let shared = self.0.facts.depth > 0 && Arc::strong_count(&self.0) > 1;
        shared.then(|| self.address())
    }

    /// Whether some value has it as a part.
    pub(crate) fn is_part(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }

    fn may_equal(&self, other: &NodeRef) -> bool {
        let (a, b) = (&self.0.facts, &other.0.facts);
        a.hash == b.hash && a.size == b.size && a.depth == b.depth
    }

    /// Whether the value nests too deeply to recurse on any thread.
    pub(crate) fn is_deep(&self) -> bool {
        self.0.facts.depth > SHALLOW
    }

    /// How deep the value nests.
    pub(crate) fn depth(&self) -> u32 {
        self.0.facts.depth
    }

    /// An `Unknown` that stands for a value the analysis gave up.
    pub(crate) fn cut(node: Node) -> NodeRef {
        let mut facts = Facts::of(&node);
        facts.cut = true;
        NodeRef(Arc::new(Inner { node, facts }))
    }

    /// Whether the analysis gave up a part of the value.
    pub(crate) fn is_cut(&self) -> bool {
        self.0.facts.cut
    }
}

/// Something about each part of a value that is used more than once.
pub(crate) type ByPart<T> = HashMap<*const Node, T, BuildHasherDefault<Mix>>;

/// Something about values, by what they hold.
pub(crate) type ByValue<T> = HashMap<NodeRef, T, BuildHasherDefault<Mix>>;

pub(crate) type BySignal<T> = HashMap<SignalId, T, BuildHasherDefault<Mix>>;

impl Node {
    /// The values it is made of, in the order they are written.
    pub fn operands(&self) -> impl DoubleEndedIterator<Item = &NodeRef> {
        let (few, many): ([Option<&NodeRef>; 3], &[NodeRef]) = match self {
            Node::Const(_) | Node::Signal { .. } | Node::Hold => ([None; 3], &[]),
            Node::Dynamic { index: n, .. } | Node::Slice { base: n, .. } => {
                ([Some(n), None, None], &[])
            }
            Node::Select { base, index, .. } => ([Some(base), Some(index), None], &[]),
            Node::Op { args, .. } | Node::Unknown(args) => ([None; 3], args),
            Node::Mux {
                cond,
                then_value,
                else_value,
                ..
            } => ([Some(cond), Some(then_value), Some(else_value)], &[]),
        };
        few.into_iter().flatten().chain(many)
    }

    fn into_operands(self) -> Vec<NodeRef> {
        match self {
            Node::Const(_) | Node::Signal { .. } | Node::Hold => Vec::new(),
            Node::Dynamic { index: n, .. } | Node::Slice { base: n, .. } => vec![n],
            Node::Select { base, index, .. } => vec![base, index],
            Node::Op { args, .. } | Node::Unknown(args) => args,
            Node::Mux {
                cond,
                then_value,
                else_value,
                ..
            } => vec![cond, then_value, else_value],
        }
    }

    /// The node with other operands, as many as it has.
    pub(crate) fn with_operands(&self, operands: Vec<NodeRef>) -> Node {
        let mut new = operands.into_iter();
        let mut next = |old: &NodeRef| new.next().unwrap_or_else(|| old.clone());
        let mut out = self.clone();
        match &mut out {
            Node::Const(_) | Node::Signal { .. } | Node::Hold => {}
            Node::Dynamic { index: n, .. } | Node::Slice { base: n, .. } => *n = next(n),
            Node::Select { base, index, .. } => (*base, *index) = (next(base), next(index)),
            Node::Op { op, args, .. } => *args = replaced(op, args, new.collect()),
            Node::Unknown(args) => args.iter_mut().for_each(|a| *a = next(a)),
            Node::Mux {
                cond,
                then_value,
                else_value,
                ..
            } => {
                *cond = next(cond);
                *then_value = next(then_value);
                *else_value = next(else_value);
            }
        }
        out
    }

    /// Hashes everything but the operands.
    fn hash_head(&self, state: &mut Mix) {
        std::mem::discriminant(self).hash(state);
        match self {
            Node::Const(v) => v.hash(state),
            Node::Signal { signal, lsb, width } => (signal, lsb, width).hash(state),
            Node::Dynamic {
                signal,
                signed,
                width,
                stride,
                bias,
                ..
            } => (signal, signed, width, stride, bias).hash(state),
            Node::Select {
                signed,
                width,
                stride,
                bias,
                ..
            } => (signed, width, stride, bias).hash(state),
            Node::Op {
                op,
                args,
                width,
                signed,
            } => (op, args.len(), width, signed).hash(state),
            Node::Slice { lsb, width, .. } => (lsb, width).hash(state),
            Node::Mux { parallel, .. } => parallel.hash(state),
            Node::Hold => {}
            Node::Unknown(args) => args.len().hash(state),
        }
    }

    /// Whether everything but the operands is equal.
    fn same_head(&self, other: &Node) -> bool {
        match (self, other) {
            (Node::Const(a), Node::Const(b)) => a == b,
            (
                Node::Signal { signal, lsb, width },
                Node::Signal {
                    signal: s,
                    lsb: l,
                    width: w,
                },
            ) => (signal, lsb, width) == (s, l, w),
            (
                Node::Dynamic {
                    signal,
                    signed,
                    width,
                    stride,
                    bias,
                    ..
                },
                Node::Dynamic {
                    signal: s,
                    signed: n,
                    width: w,
                    stride: t,
                    bias: b,
                    ..
                },
            ) => (signal, signed, width, stride, bias) == (s, n, w, t, b),
            (
                Node::Select {
                    signed,
                    width,
                    stride,
                    bias,
                    ..
                },
                Node::Select {
                    signed: n,
                    width: w,
                    stride: t,
                    bias: b,
                    ..
                },
            ) => (signed, width, stride, bias) == (n, w, t, b),
            (
                Node::Op {
                    op,
                    args,
                    width,
                    signed,
                },
                Node::Op {
                    op: o,
                    args: a,
                    width: w,
                    signed: s,
                },
            ) => (op, args.len(), width, signed) == (o, a.len(), w, s),
            (
                Node::Slice { lsb, width, .. },
                Node::Slice {
                    lsb: l, width: w, ..
                },
            ) => (lsb, width) == (l, w),
            (Node::Mux { parallel, .. }, Node::Mux { parallel: p, .. }) => parallel == p,
            (Node::Hold, Node::Hold) => true,
            (Node::Unknown(a), Node::Unknown(b)) => a.len() == b.len(),
            _ => false,
        }
    }

    /// Nodes of the tree that the value stands for, at most `u32::MAX`.
    pub(crate) fn size(&self) -> u32 {
        self.operands()
            .fold(1, |n: u32, a| n.saturating_add(a.0.facts.size))
    }

    /// Calls `f` on this node and every node below it. A part that a value of
    /// more than 65,536 nodes uses several times is visited once.
    pub fn visit(&self, f: &mut impl FnMut(&Node)) {
        self.walk(self.size() > LARGE, &[], f);
    }

    /// [`Node::visit`] that visits every part once.
    pub(crate) fn visit_parts(&self, f: &mut impl FnMut(&Node)) {
        self.walk(true, &[], f);
    }

    /// [`Node::visit_parts`] without the parts that equal one of `known`.
    pub(crate) fn visit_unknown_parts(&self, known: &[NodeRef], f: &mut impl FnMut(&Node)) {
        self.walk(true, known, f);
    }

    fn walk(&self, once: bool, skip: &[NodeRef], f: &mut impl FnMut(&Node)) {
        let mut seen: ByPart<()> = HashMap::default();
        let mut open = Vec::new();
        let mut n = self;
        loop {
            let skipped = skip.iter().any(|s| **s == *n);
            if !skipped {
                f(n);
            }
            match n {
                _ if skipped => {}
                Node::Const(_) | Node::Signal { .. } | Node::Hold => {}
                Node::Op { args, .. } | Node::Unknown(args) => open.extend(args.iter().rev()),
                _ => open.extend(n.operands().rev()),
            }
            n = loop {
                let Some(next) = open.pop() else { return };
                let part = next.part().filter(|_| once);
                if part.is_none_or(|p| seen.insert(p, ()).is_none()) {
                    break next;
                }
            };
        }
    }

    /// Signals the value reads, data and conditions alike.
    pub fn signals(&self) -> Vec<SignalId> {
        let mut out = Vec::new();
        self.add_signals(&mut out);
        out
    }

    /// Puts the signals it reads into the empty list `out`.
    pub(crate) fn add_signals(&self, out: &mut Vec<SignalId>) {
        self.visit_parts(&mut |n| {
            if let Node::Signal { signal, .. } | Node::Dynamic { signal, .. } = n {
                out.push(*signal);
            }
        });
        out.sort();
        out.dedup();
    }

    /// A condition: an operator with a one-bit result.
    pub(crate) fn logic(op: &'static str, args: Vec<NodeRef>) -> Node {
        Node::Op {
            op: op.into(),
            args,
            width: 1,
            signed: false,
        }
    }

    /// Number of bits, when the value alone says so.
    pub fn width(&self) -> Option<u32> {
        let width = match self {
            Node::Const(v) => v.width(),
            Node::Signal { width, .. }
            | Node::Dynamic { width, .. }
            | Node::Select { width, .. }
            | Node::Op { width, .. }
            | Node::Slice { width, .. } => *width,
            Node::Mux {
                then_value,
                else_value,
                ..
            } => then_value.0.facts.width.max(else_value.0.facts.width),
            Node::Hold | Node::Unknown(_) => u32::MAX,
        };
        (width != u32::MAX).then_some(width)
    }

    /// Whether some path keeps the previous value.
    pub fn holds(&self) -> bool {
        matches!(self, Node::Hold) || self.operands().any(|n| n.0.facts.holds)
    }

    /// Whether some path drives high impedance. Operators turn z operands
    /// into x (LRM 11.4), so only values passed through unchanged count.
    pub fn has_z(&self) -> bool {
        let has = |n: &NodeRef| n.0.facts.has_z;
        match self {
            Node::Const(v) => !v.is_known() && (0..v.width()).any(|i| v.get(i) == Bit::Z),
            Node::Op { op, .. } if is_operator(op) => false,
            Node::Op { args, .. } | Node::Unknown(args) => args.iter().any(has),
            Node::Slice { base, .. } | Node::Select { base, .. } => has(base),
            Node::Mux {
                then_value,
                else_value,
                ..
            } => has(then_value) || has(else_value),
            Node::Signal { .. } | Node::Dynamic { .. } | Node::Hold => false,
        }
    }

    /// Readable text, with signal names given by `name`. A value of more
    /// than 65,536 nodes starts with the parts it uses several times, as in
    /// `(let $1 = (a ^ b), $2 = ($1 + $1) in ($2 & $1))`.
    pub fn text(&self, name: &dyn Fn(SignalId, u32, u32) -> String) -> String {
        let mut out = String::new();
        self.write(&mut out, &|out: &mut String, s, lsb, w| {
            out.push_str(&name(s, lsb, w));
        });
        out
    }

    /// The parts with operands that are used more than once, each after the
    /// ones it uses.
    fn shared_parts(&self) -> Vec<&NodeRef> {
        let mut uses: ByPart<u32> = HashMap::default();
        let mut order: Vec<&NodeRef> = Vec::new();
        // Parts to enter, and parts whose operands are done.
        let mut open: Vec<(&NodeRef, bool)> = Vec::new();
        open.extend(self.operands().rev().map(|n| (n, false)));
        while let Some((n, done)) = open.pop() {
            if done {
                order.push(n);
                continue;
            }
            let first = match n.part() {
                Some(part) => {
                    let uses = uses.entry(part).or_default();
                    *uses += 1;
                    *uses == 1
                }
                None => true,
            };
            if first {
                open.push((n, true));
                open.extend(n.operands().rev().map(|n| (n, false)));
            }
        }
        order.retain(|n| uses.get(&n.address()).is_some_and(|u| *u > 1));
        order
    }

    /// Appends the text to `out`, with signal names appended by `name`.
    fn write(&self, out: &mut String, name: &impl Fn(&mut String, SignalId, u32, u32)) {
        match self.size() > LARGE {
            true => self.write_parts(out, name),
            false => self.write_tree(out, name, &HashMap::default()),
        }
    }

    /// Appends the text with a name for each part that is used several times.
    fn write_parts(&self, out: &mut String, name: &impl Fn(&mut String, SignalId, u32, u32)) {
        let mut names: ByPart<usize> = HashMap::default();
        for (i, part) in self.shared_parts().into_iter().enumerate() {
            let _ = write!(out, "{}${} = ", if i == 0 { "(let " } else { ", " }, i + 1);
            part.write_tree(out, name, &names);
            names.insert(part.address(), i + 1);
        }
        out.push_str(if names.is_empty() { "" } else { " in " });
        self.write_tree(out, name, &names);
        out.push_str(if names.is_empty() { "" } else { ")" });
    }

    /// Appends the text with the names of the parts that have one.
    fn write_tree(
        &self,
        out: &mut String,
        name: &impl Fn(&mut String, SignalId, u32, u32),
        names: &ByPart<usize>,
    ) {
        // Values begun, each with the number of its operands written.
        let mut open: Vec<(&Node, usize)> = Vec::new();
        let mut at = (self, 0);
        loop {
            let (node, written) = at;
            let next = node.write_step(written, out, name, names);
            if let Some(number) = next.and_then(|n| names.get(&std::ptr::from_ref(n))) {
                let _ = write!(out, "${number}");
                at = (node, written + 1);
                continue;
            }
            at = match next {
                Some(operand) => {
                    open.push((node, written + 1));
                    (operand, 0)
                }
                None => match open.pop() {
                    Some(rest) => rest,
                    None => return,
                },
            };
        }
    }

    /// What stands before and after the index of a select from a signal, from
    /// the names of the bits at two indexes that differ in nothing else.
    fn around_index(
        &self,
        name: &impl Fn(&mut String, SignalId, u32, u32),
    ) -> Option<(String, String)> {
        let Node::Dynamic {
            signal,
            index,
            width,
            stride,
            bias,
            ..
        } = self
        else {
            return None;
        };
        // An index over several rows counts from the first word of all.
        let most = index.width().filter(|w| *w < 32).map(|w| (1i64 << w) - 1);
        let at = |k: i64| {
            let lsb = bias.checked_add(k.checked_mul(*stride)?)?;
            let mut text = String::new();
            name(&mut text, *signal, u32::try_from(lsb).ok()?, *width);
            Some(text)
        };
        // LRM 11.5.1: `+:` counts up from its index and `-:` down.
        let kind = |text: &str, k: i64| {
            if text == k.to_string() {
                return Some(String::new());
            }
            let (a, b) = text.split_once(':')?;
            let (a, b): (i64, i64) = (a.parse().ok()?, b.parse().ok()?);
            let (low, high) = (a.min(b), a.max(b));
            let count = high - low + 1;
            match (low == k, high == k) {
                (true, _) => Some(format!(" +: {count}")),
                (_, true) => Some(format!(" -: {count}")),
                _ => None,
            }
        };
        let mut whole = String::new();
        name(&mut whole, *signal, 0, u32::MAX);
        let both = |k: i64| {
            let (a, b) = (at(k)?, at(k + 1)?);
            for (open, _) in a.match_indices('[') {
                let index = |text: &'_ str| {
                    let end = open + text.get(open..)?.find(']')?;
                    Some((
                        text.get(open + 1..end)?.to_string(),
                        text[end..].to_string(),
                    ))
                };
                let ((x, rest), (y, other)) = (index(&a)?, index(&b)?);
                if x == y {
                    continue;
                }
                let same = a[..=open] == b[..=open] && rest == other;
                let row = |t: String| t.get(..=open) == a.get(..=open);
                let leaves = most.is_none_or(|k| at(k).is_some_and(|t| !row(t)));
                let inner = a[whole.len()..open].contains('[');
                let first = at(-1).is_none_or(|t| t[whole.len()..].starts_with("[-"));
                let same = same && !(inner && first && leaves);
                let how = kind(&x, k).filter(|how| kind(&y, k + 1).as_ref() == Some(how));
                return same.then_some((a[..=open].to_string(), how? + &rest));
            }
            None
        };
        const PROBES: i64 = 8;
        let first = bias.checked_neg()?.checked_div(*stride)?;
        let near = (first - 1..first + PROBES).chain(first - PROBES..first - 1);
        both(0).or_else(|| near.filter_map(both).next())
    }

    /// Appends the text up to the operand after the first `written` ones and
    /// returns that operand, or appends the end of the text.
    fn write_step<'a>(
        &'a self,
        written: usize,
        out: &mut String,
        name: &impl Fn(&mut String, SignalId, u32, u32),
        names: &ByPart<usize>,
    ) -> Option<&'a Node> {
        let mut then = |text: &str, next: Option<&'a NodeRef>| {
            out.push_str(text);
            next.map(|n| &**n)
        };
        let brackets = |n: &NodeRef| match is_unary(n) && !names.contains_key(&n.address()) {
            true => ("(", ")"),
            false => ("", ""),
        };
        match self {
            Node::Const(v) => then(&logic_text(v), None),
            Node::Signal { signal, lsb, width } => {
                name(out, *signal, *lsb, *width);
                None
            }
            Node::Dynamic { signal, index, .. } => {
                let (before, after) = self.around_index(name).unwrap_or_else(|| {
                    let mut before = String::new();
                    name(&mut before, *signal, 0, u32::MAX);
                    before.push('[');
                    (before, "]".into())
                });
                if written > 0 {
                    return then(&after, None);
                }
                out.push_str(&before);
                Some(index)
            }
            Node::Select {
                base,
                index,
                width,
                stride,
                bias,
                ..
            } => match written {
                0 => then(brackets(base).0, Some(base)),
                1 => {
                    then(brackets(base).1, None);
                    then("[", Some(index))
                }
                _ => {
                    let below = 1 - i64::from(*width);
                    let _ = match (*stride, *bias) {
                        (1, 0) if *width == 1 => Ok(()),
                        (1, 0) => write!(out, " +: {width}"),
                        (1, bias) if bias == below => write!(out, " -: {width}"),
                        (stride, 0) => write!(out, " * {stride} +: {width}"),
                        (stride, bias) if bias < 0 => {
                            write!(out, " * {stride} - {} +: {width}", bias.unsigned_abs())
                        }
                        (stride, bias) => write!(out, " * {stride} + {bias} +: {width}"),
                    };
                    out.push(']');
                    None
                }
            },
            Node::Op { op, args, .. } => match (&**op, args.as_slice()) {
                ("{}", _) => write_list(out, "{", args, written, "}"),
                (o, [a]) if is_operator(o) => match written {
                    0 => {
                        then(o, None);
                        then(brackets(a).0, Some(a))
                    }
                    _ => then(brackets(a).1, None),
                },
                (o, [a]) if is_replication(o) => {
                    let named = names.contains_key(&a.address());
                    let copied = match &**a {
                        Node::Op { op, args, .. } if op == "{}" && !named => args,
                        _ => args,
                    };
                    write_list(out, o.trim_end_matches('}'), copied, written, "}}")
                }
                (o, [a, b]) if is_operator(o) => match written {
                    0 => then("(", Some(a)),
                    1 => {
                        out.push(' ');
                        out.push_str(o);
                        out.push(' ');
                        Some(b)
                    }
                    _ => then(")", None),
                },
                (o, _) => {
                    if written == 0 {
                        out.push_str(o);
                    }
                    write_list(out, "(", args, written, ")")
                }
            },
            Node::Slice { base, lsb, width } => {
                if written == 0 {
                    return then(brackets(base).0, Some(base));
                }
                then(brackets(base).1, None);
                let hi = lsb.saturating_add(*width).saturating_sub(1);
                let _ = if *width == 1 {
                    write!(out, "[{lsb}]")
                } else {
                    write!(out, "[{hi}:{lsb}]")
                };
                None
            }
            Node::Mux {
                cond,
                then_value,
                else_value,
                parallel,
            } => match written {
                0 => then(if *parallel { "(unique " } else { "(" }, Some(cond)),
                1 => then(" ? ", Some(then_value)),
                2 => then(" : ", Some(else_value)),
                _ => then(")", None),
            },
            Node::Hold => then("hold", None),
            Node::Unknown(args) => write_list(out, "unknown(", args, written, ")"),
        }
    }
}

/// [`Node::write_step`] of a list between `open` and `close`.
fn write_list<'a>(
    out: &mut String,
    open: &str,
    args: &'a [NodeRef],
    written: usize,
    close: &str,
) -> Option<&'a Node> {
    if written == 0 {
        out.push_str(open);
    }
    let next = args.get(written);
    out.push_str(match next {
        Some(_) if written == 0 => "",
        Some(_) => ", ",
        None => close,
    });
    next.map(|n| &**n)
}

/// Appends the text of `node` with full signal names.
pub(crate) fn write_node(out: &mut String, design: &Design, node: &Node) {
    node.write(out, &|out: &mut String, s, lsb, w| {
        write_signal(out, design, s, lsb, w);
    });
}

/// Text of `node` with full signal names.
pub fn node_text(design: &Design, node: &Node) -> String {
    let mut out = String::new();
    write_node(&mut out, design, node);
    out
}

/// Whether the text of a value starts with a unary operator. LRM A.8.3: the
/// operand of another one is a primary.
fn is_unary(n: &Node) -> bool {
    match n {
        Node::Const(v) => logic_text(v).starts_with('-'),
        Node::Op { op, args, .. } => args.len() == 1 && is_operator(op),
        _ => false,
    }
}

/// Whether `op` is an operator symbol, not the name of a function.
pub fn is_operator(op: &str) -> bool {
    op.chars().all(|c| "+-*/%&|^~!<>=?".contains(c))
}

/// Whether `op` is a replication, spelled `{4{}}`.
pub fn is_replication(op: &str) -> bool {
    op.starts_with('{') && op != "{}"
}

/// Whether the second operand of `**` is a signed number.
pub(crate) fn is_signed_exponent(n: &Node) -> bool {
    match n {
        Node::Const(v) => v.is_signed(),
        Node::Op { op, .. } => op == "$signed",
        _ => false,
    }
}

/// `v` as an exponent. The operator does not say its sign, which is its own
/// (LRM 11.4.3).
pub(crate) fn exponent(v: NodeRef, signed: bool) -> NodeRef {
    let op = if signed { "$signed" } else { "$unsigned" };
    let node = match (&*v, v.width()) {
        _ if is_signed_exponent(&v) == signed => return v,
        (Node::Const(c), _) => Node::Const(c.clone().with_signed(signed)),
        (_, Some(width)) => Node::Op {
            op: op.into(),
            args: vec![v],
            width,
            signed,
        },
        _ => return v,
    };
    node.into()
}

/// The operands `new` of an operator in place of `old`. An exponent keeps the
/// sign of the one before it.
pub(crate) fn replaced(op: &str, old: &[NodeRef], mut new: Vec<NodeRef>) -> Vec<NodeRef> {
    if let ("**", [_, before], [_, after]) = (op, old, new.as_mut_slice()) {
        *after = exponent(after.clone(), is_signed_exponent(before));
    }
    new
}

/// Full name of a signal, with the member or the select that gives bits
/// `lsb..lsb + width` when they are not the whole signal. Bits that no select
/// gives, such as parts of two array elements, are written `{high:low}`.
pub fn signal_name(design: &Design, sig: SignalId, lsb: u32, width: u32) -> String {
    let mut out = String::new();
    write_signal(&mut out, design, sig, lsb, width);
    out
}

/// Appends [`signal_name`] to `out`.
pub(crate) fn write_signal(out: &mut String, design: &Design, sig: SignalId, lsb: u32, width: u32) {
    let inst = &design[sig.instance()];
    out.push_str(&inst.path);
    out.push('.');
    let Some(s) = inst.signals.get(sig.index()) else {
        out.push('?');
        return;
    };
    out.push_str(&s.name);
    if width != u32::MAX && (lsb != 0 || width < total_width(&s.ty)) {
        write_select(out, &s.ty, lsb, width);
    }
}

/// Number of bits of a value of type `ty`, unpacked dimensions included.
pub fn total_width(ty: &Ty) -> u32 {
    ty.unpacked_sizes()
        .iter()
        .fold(ty.width(), |w, &n| w.saturating_mul(n))
}

#[cfg(test)]
mod tests {
    use verilox_elab::internal;

    use super::*;

    fn next(seed: &mut u32, n: usize) -> usize {
        *seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (*seed >> 16) as usize % n
    }

    /// Values in which later ones use earlier ones.
    fn values(seed: &mut u32, count: usize) -> Vec<NodeRef> {
        let signal = |i| SignalId::new(internal::instance_at(0), i);
        let mut out: Vec<NodeRef> = (0..3)
            .map(|i| {
                let signal = signal(i);
                let (lsb, width) = (0, 8);
                Node::Signal { signal, lsb, width }.into()
            })
            .collect();
        for _ in 0..count {
            let from = out.len().saturating_sub(5);
            let mut old = || out[from + next(seed, out.len() - from)].clone();
            let (a, b, c) = (old(), old(), old());
            let op = |op: &'static str, args| Node::Op {
                op: op.into(),
                args,
                width: 8,
                signed: false,
            };
            out.push(NodeRef::from(match next(seed, 6) {
                0 => Node::Mux {
                    cond: a,
                    then_value: b,
                    else_value: c,
                    parallel: false,
                },
                1 => Node::Slice {
                    base: a,
                    lsb: 1,
                    width: 4,
                },
                2 => op("{2{}}", vec![op("{}", vec![a, b]).into()]),
                3 => op("~", vec![a]),
                4 => op("f", vec![a, b, c]),
                _ => op("+", vec![a, b]),
            }));
        }
        out
    }

    fn name(out: &mut String, signal: SignalId, _: u32, _: u32) {
        let _ = write!(out, "s{}", signal.index());
    }

    /// Text with the names replaced by what they stand for.
    fn expanded(text: &str) -> String {
        let Some(mut rest) = text.strip_prefix("(let $1 = ") else {
            return text.into();
        };
        let mut parts: Vec<String> = Vec::new();
        let fill = |text: &str, parts: &[String]| {
            let numbered = parts.iter().enumerate().rev();
            numbered.fold(text.to_string(), |t, (i, p)| {
                let name = format!("${}", i + 1);
                if !p.starts_with('~') {
                    return t.replace(&name, p);
                }
                t.replace(&format!("~{name}"), &format!("~({p})"))
                    .replace(&format!("{name}["), &format!("({p})["))
                    .replace(&name, p)
            })
        };
        while let Some((part, after)) = rest.split_once(&format!(", ${} = ", parts.len() + 2)) {
            parts.push(fill(part, &parts));
            rest = after;
        }
        let (last, value) = rest.split_once(" in ").unwrap_or_default();
        parts.push(fill(last, &parts));
        fill(&value[..value.len() - 1], &parts)
    }

    #[test]
    fn names_stand_for_their_parts() {
        let mut seed = 3;
        let mut named = 0;
        for _ in 0..300 {
            let all = values(&mut seed, 12);
            let Some(n) = all.last() else { return };
            let (mut parts, mut tree) = (String::new(), String::new());
            n.write_parts(&mut parts, &name);
            n.write_tree(&mut tree, &name, &HashMap::default());
            named += usize::from(parts != tree);
            assert_eq!(expanded(&parts), tree, "{parts}");
        }
        assert!(named > 100);
    }

    #[test]
    fn values_built_twice_are_equal() {
        let hash = |n: &NodeRef| {
            let mut mix = Mix::default();
            n.hash(&mut mix);
            mix.finish()
        };
        let twice = |count| [values(&mut 9, count), values(&mut 9, count)];
        for count in [5, 40, 5000] {
            let [a, b] = twice(count);
            let checked = a.len().saturating_sub(40).max(3);
            for (x, y) in a.iter().zip(&b).skip(checked) {
                assert!(x == y && hash(x) == hash(y) && !x.same(y));
            }
            for pair in a[checked..].windows(2) {
                assert_eq!(pair[0] == pair[1], *pair[0] == *pair[1]);
            }
            assert!(a.last() != a.first());
        }
    }
}
