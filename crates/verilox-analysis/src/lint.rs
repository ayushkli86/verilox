// SPDX-License-Identifier: Apache-2.0
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use verilox_const::{Bit, LogicVec};
use verilox_diag::{Code, Diagnostic};
use verilox_elab::internal::logic_text;
use verilox_elab::ir::{CaseItem, CaseKind, Edge, Expr, ExprKind, Process, ProcessKind, Stmt};
use verilox_elab::{Base, Design, SignalId};
use verilox_span::Span;

use crate::clock::{Clock, Timing};
use crate::cone::sources;
use crate::dataflow::{total_width, Dataflow, Driver, DriverKind};
use crate::exec::{named_with_calls, reachable, Seg};
use crate::node::{is_operator, is_replication, ByPart, Node, NodeRef};
use crate::ranges::Ranges;
use crate::select::{write_select, SignalBits};

/// Findings about processes, by location: every instance of a module has
/// the same ones.
#[derive(Default)]
pub(crate) struct Lint {
    /// By case label; none when it can be chosen in some round of a loop or
    /// some instance.
    cases: BTreeMap<Span, Option<Diagnostic>>,
    /// By process, with a number that tells findings about one apart.
    lists: BTreeMap<(Span, usize), List>,
    races: BTreeMap<Span, Diagnostic>,
}

/// A finding about some bits, whose names go between the two texts.
struct List {
    code: Code,
    message: [String; 2],
    bits: BTreeMap<SignalId, Ranges>,
}

/// Largest value, times its width, whose bits are looked at one by one.
const MAX_BITWISE: u32 = 1 << 16;

/// An edge-triggered process.
pub(crate) struct Clocked {
    pub clock: Clock,
    /// The bits it assigns with `=`, and where.
    blocking: BTreeMap<SignalId, Vec<(SignalBits, Span)>>,
    /// The bits it reads that it does not assign.
    read: BTreeMap<SignalId, Ranges>,
}

impl Clocked {
    pub fn new<'a>(
        clock: Clock,
        body: &Stmt,
        assigned: &[SignalBits],
        values: impl Iterator<Item = &'a NodeRef>,
    ) -> Clocked {
        let mut blocking = BTreeMap::new();
        blocking_targets(body, &mut blocking);
        let own = by_signal(assigned);
        let mut read = BTreeMap::new();
        read_outside(values, &[], &[&own], |bits| bits, &mut read);
        Clocked {
            clock,
            blocking,
            read,
        }
    }
}

fn by_signal(bits: &[SignalBits]) -> BTreeMap<SignalId, Ranges> {
    let mut out: BTreeMap<SignalId, Ranges> = BTreeMap::new();
    for b in bits {
        out.entry(b.signal).or_default().add(b.lsb, b.end());
    }
    out
}

/// The bits in both sets.
fn common(
    a: &BTreeMap<SignalId, Ranges>,
    b: &BTreeMap<SignalId, Ranges>,
) -> BTreeMap<SignalId, Ranges> {
    let mut out: BTreeMap<SignalId, Ranges> = BTreeMap::new();
    for (s, a) in a {
        for (low, end) in a.iter() {
            for (low, end) in b.get(s).iter().flat_map(|b| b.within(low, end)) {
                out.entry(*s).or_default().add(low, end);
            }
        }
    }
    out
}

/// The bits that bits `low..end` of `v` depend on.
fn read_by(v: &NodeRef, bits: (u32, u32)) -> BTreeMap<SignalId, Ranges> {
    let mut out: BTreeMap<SignalId, Ranges> = BTreeMap::new();
    sources(v, bits, &mut |s, low, end| {
        out.entry(s).or_default().add(low, end);
    });
    out
}

/// Adds the bits that `values` read outside the parts `whole` and that are
/// in none of `known` to `out`; `inside` cuts them to the size of the signal.
fn read_outside<'a>(
    values: impl Iterator<Item = &'a NodeRef>,
    whole: &[NodeRef],
    known: &[&BTreeMap<SignalId, Ranges>],
    inside: impl Fn(SignalBits) -> SignalBits,
    out: &mut BTreeMap<SignalId, Ranges>,
) {
    for v in values {
        v.visit_unknown_parts(whole, &mut |n| {
            let bits = inside(match n {
                Node::Signal { signal, lsb, width } => SignalBits::new(*signal, *lsb, *width),
                Node::Dynamic { signal, .. } => SignalBits::all(*signal),
                _ => return,
            });
            let mut open = vec![(bits.lsb, bits.end())];
            for known in known.iter().filter_map(|k| k.get(&bits.signal)) {
                let left = open.iter().flat_map(|(a, b)| known.missing(*a, *b));
                open = left.collect();
            }
            if !open.is_empty() {
                let out = out.entry(bits.signal).or_default();
                open.iter().for_each(|(a, b)| out.add(*a, *b));
            }
        });
    }
}

/// Calls `f` on the bits that `v` reads at known places, unless what it does
/// with them is not known.
fn named_bits(v: &NodeRef, f: &mut impl FnMut(SignalBits)) {
    let mut seen: ByPart<()> = ByPart::default();
    let mut open = vec![v];
    while let Some(n) = open.pop() {
        match &**n {
            Node::Signal { signal, lsb, width } => f(SignalBits::new(*signal, *lsb, *width)),
            Node::Unknown(_) => {}
            Node::Dynamic { index, .. } | Node::Select { index, .. } => open.push(index),
            _ if n.part().is_none_or(|p| seen.insert(p, ()).is_none()) => {
                open.extend(n.operands());
            }
            _ => {}
        }
    }
}

/// Whether operands of the value `v` can change without a change of it.
pub(crate) fn is_computed(v: &Node) -> bool {
    match v {
        Node::Op { op, args, .. } => {
            let keeps = matches!(&**op, "{}" | "$signed" | "$unsigned" | "~" | "-" | "+")
                && (args.len() == 1 || op == "{}");
            let one_bit = op == "!" && args.iter().all(|a| a.width() == Some(1));
            match keeps || one_bit || is_replication(op) {
                true => args.iter().any(|a| is_computed(a)),
                false => is_operator(op),
            }
        }
        Node::Slice { base, .. } => is_computed(base),
        Node::Mux { .. } => true,
        _ => false,
    }
}

/// The name of bits within their instance.
pub(crate) fn local_name(design: &Design, b: SignalBits) -> Option<String> {
    let s = design[b.signal.instance()].signals.get(b.signal.index())?;
    let mut name = s.name.clone();
    write_select(&mut name, &s.ty, b.lsb, b.width);
    Some(name)
}

/// The bits of a signal that an assignment to `e` can change.
fn target(e: &Expr) -> Option<SignalBits> {
    match &e.kind {
        ExprKind::Signal { signal, lsb, .. } => Some(SignalBits::new(*signal, *lsb, e.width)),
        ExprKind::Dynamic { signal, .. } => Some(SignalBits::all(*signal)),
        ExprKind::Slice { base, .. } | ExprKind::Select { base, .. } => target(base),
        _ => None,
    }
}

fn blocking_targets(s: &Stmt, out: &mut BTreeMap<SignalId, Vec<(SignalBits, Span)>>) {
    match s {
        Stmt::Assign {
            lhs,
            blocking: true,
            span,
            ..
        } => {
            for bits in lhs.iter().filter_map(target) {
                out.entry(bits.signal).or_default().push((bits, *span));
            }
        }
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            blocking_targets(then_branch, out);
            else_branch.iter().for_each(|s| blocking_targets(s, out));
        }
        Stmt::Case { items, default, .. } => {
            items.iter().for_each(|i| blocking_targets(&i.body, out));
            default.iter().for_each(|s| blocking_targets(s, out));
        }
        Stmt::Block(v) => v.iter().for_each(|s| blocking_targets(s, out)),
        Stmt::Loop { body, .. } => blocking_targets(body, out),
        _ => {}
    }
}

impl Lint {
    pub fn case_items(&mut self, s: &Stmt) {
        match s {
            Stmt::Case {
                selector,
                items,
                default,
                kind,
                ..
            } => {
                self.covered_items(selector, items, *kind);
                items.iter().for_each(|i| self.case_items(&i.body));
                default.iter().for_each(|s| self.case_items(s));
            }
            Stmt::If {
                then_branch,
                else_branch,
                ..
            } => {
                self.case_items(then_branch);
                else_branch.iter().for_each(|s| self.case_items(s));
            }
            Stmt::Block(v) => v.iter().for_each(|s| self.case_items(s)),
            Stmt::Loop { body, .. } => self.case_items(body),
            _ => {}
        }
    }

    /// LRM 12.5: the first item that matches is the one that runs.
    fn covered_items(&mut self, selector: &Expr, items: &[CaseItem], kind: CaseKind) {
        const PATTERNS: usize = 256;
        let wild = |b: Bit| match kind {
            CaseKind::Case => false,
            CaseKind::Casez => b == Bit::Z,
            _ => matches!(b, Bit::X | Bit::Z),
        };
        // LRM 12.5: the labels and the selector are extended to the widest
        // of them, as signed values when all are signed.
        let labels = items.iter().flat_map(|i| &i.labels);
        let all = || labels.clone().chain([selector]);
        let width = all().map(|e| e.width).max().unwrap_or(0);
        let signed = all().all(|e| e.signed);
        if kind == CaseKind::Inside && !signed && all().any(|e| e.signed && e.width < width) {
            return;
        }
        let mut exact: HashSet<LogicVec> = HashSet::new();
        let mut patterns: Vec<Vec<Bit>> = Vec::new();
        for item in items {
            let mut own = Vec::new();
            for label in &item.labels {
                let ExprKind::Const(v) = &label.kind else {
                    continue;
                };
                let whole = v.clone().with_signed(signed).resize(width);
                let bits: Vec<Bit> = (0..width).map(|i| whole.get(i)).collect();
                let covers = |p: &Vec<Bit>| p.iter().zip(&bits).all(|(p, b)| wild(*p) || p == b);
                if exact.contains(&whole) || patterns.iter().any(covers) {
                    self.cases.entry(label.span).or_insert_with(|| {
                        let message = format!("an earlier case item covers '{}'", logic_text(v));
                        Some(Diagnostic::new(Code::CaseCovered, label.span, message))
                    });
                } else {
                    self.cases.insert(label.span, None);
                    own.push((whole, bits));
                }
            }
            for (whole, bits) in own {
                if bits.iter().any(|b| wild(*b)) && patterns.len() < PATTERNS {
                    patterns.push(bits);
                }
                exact.insert(whole);
            }
        }
    }

    /// Records what an `always` block reads outside its list, which has the
    /// bits `listed` and expressions with the values `computed`. `values` are
    /// what the block assigns and what that depends on.
    pub fn sensitivity<'a>(
        &mut self,
        design: &Design,
        p: &Process,
        (listed, computed): (&[SignalBits], &[NodeRef]),
        assigned: &[SignalBits],
        values: impl Iterator<Item = &'a NodeRef>,
    ) {
        let levels = p.events.iter().all(|e| e.edge == Edge::Any);
        if p.kind != ProcessKind::Always || !levels {
            return;
        }
        // LRM 9.4.2.2: `@*` waits for what its statements name.
        let named = match p.implicit {
            true => named_with_calls(p),
            false => None,
        };
        let listed = named.as_deref().unwrap_or(listed);
        let is_event = |s: SignalId| {
            let ty = design[s.instance()].signals.get(s.index()).map(|s| &s.ty);
            ty.is_none_or(|t| t.base == Base::Other)
        };
        let nothing = listed.is_empty() && computed.is_empty();
        if nothing || listed.iter().any(|b| is_event(b.signal)) {
            return;
        }
        let inside = |b: SignalBits| {
            let size = total_width(design, b.signal);
            let lsb = b.lsb.min(size);
            SignalBits::new(b.signal, lsb, b.end().min(size) - lsb)
        };
        let known = [&by_signal(listed), &by_signal(assigned)];
        let mut missing = BTreeMap::new();
        read_outside(values, computed, &known, inside, &mut missing);
        let mut operands = BTreeMap::new();
        read_outside(computed.iter(), &[], &known, inside, &mut operands);
        operands.retain(|s, _| missing.contains_key(s));
        missing.retain(|s, _| !operands.contains_key(s));
        let lacks = match p.implicit {
            true => [
                "'@*' does not wait for ",
                ", which only a function it calls reads",
            ],
            false => ["sensitivity list lacks ", ""],
        };
        let inside = [
            "sensitivity list has ",
            " only in an expression, which may not change with it",
        ];
        for (number, message, bits) in [(0, lacks, missing), (2, inside, operands)] {
            if !bits.is_empty() {
                self.lists.entry((p.span, number)).or_insert_with(|| List {
                    code: Code::Sensitivity,
                    message: message.map(String::from),
                    bits,
                });
            }
        }
    }

    /// LRM 9.2.2.2.1, 9.4.2: a combinational block does not run again for what
    /// it assigns itself, so a simulator keeps what an earlier statement got
    /// from the old value. Latches and loops are reported on their own.
    pub fn read_first(
        &mut self,
        p: &Process,
        reads: &BTreeSet<SignalId>,
        values: &[(SignalId, Seg)],
    ) {
        let waits = p.implicit || !p.events.is_empty();
        let comb = match p.kind {
            ProcessKind::AlwaysComb => true,
            ProcessKind::Always => waits && p.events.iter().all(|e| e.edge == Edge::Any),
            _ => false,
        };
        let itself = || values.iter().any(|(s, _)| reads.contains(s));
        if !comb || !itself() || self.lists.contains_key(&(p.span, 1)) {
            return;
        }
        let mut targets = BTreeMap::new();
        blocking_targets(&p.body, &mut targets);
        let targets = targets.into_values().flatten().map(|(b, _)| b);
        let own = by_signal(&targets.collect::<Vec<_>>());
        let old = |v: &NodeRef| {
            let mut named = Vec::new();
            named_bits(v, &mut |b| named.push(b));
            common(&by_signal(&named), &own)
        };
        let mut assigned: BTreeMap<SignalId, Ranges> = BTreeMap::new();
        let mut read: BTreeMap<SignalId, Ranges> = BTreeMap::new();
        for (signal, seg) in values {
            let mut bits = old(&seg.node);
            if !bits.is_empty() {
                let node = reachable(&seg.node);
                bits = common(&old(&node), &read_by(&node, (0, seg.width)));
            }
            let (low, end) = (seg.lsb, seg.lsb.saturating_add(seg.width));
            let reads_own = |bits: &BTreeMap<SignalId, Ranges>, low: u32, end: u32| {
                let own = bits.get(signal);
                own.is_some_and(|b| b.within(low, end).next().is_some())
            };
            let assigned = assigned.entry(*signal).or_default();
            let small = seg.width.saturating_mul(seg.node.size()) <= MAX_BITWISE;
            let latch = seg.node.holds();
            if !latch && !reads_own(&bits, low, end) {
                assigned.add(low, end);
            } else if !latch && small {
                for at in low..end {
                    let b = at - low;
                    if !reads_own(&read_by(&seg.node, (b, b + 1)), at, at + 1) {
                        assigned.add(at, at + 1);
                    }
                }
            }
            for (s, ranges) in bits {
                let read = read.entry(s).or_default();
                ranges.iter().for_each(|(a, b)| read.add(a, b));
            }
        }
        let read = common(&read, &assigned);
        if !read.is_empty() {
            let found = List {
                code: Code::ReadFirst,
                message: [
                    "block reads ".into(),
                    ", which it assigns later, so a simulator uses the old value".into(),
                ],
                bits: read,
            };
            self.lists.insert((p.span, 1), found);
        }
    }

    /// LRM 9.4.2: a process runs on each of its edges, so one that is no
    /// clock has to load a constant or keep the register. `values` are what
    /// the process assigns.
    pub fn resets<'a>(
        &mut self,
        design: &Design,
        process: Span,
        timing: &Timing,
        values: impl Iterator<Item = (SignalBits, &'a NodeRef)> + Clone,
    ) {
        let is_fixed = |n: &NodeRef| matches!(**n, Node::Const(_) | Node::Hold);
        let reads = |n: &NodeRef, edges: &[Clock]| {
            let mut found = false;
            n.visit_parts(&mut |x| found |= edges.iter().any(|e| e.is_read_by(x)));
            found
        };
        if self.lists.contains_key(&(process, 1)) {
            return;
        }
        let mut number = 0;
        let mut add = |code, before: String, bits: Vec<SignalBits>, after: &str| {
            if !bits.is_empty() {
                number += 1;
                let found = List {
                    code,
                    message: [before, after.into()],
                    bits: by_signal(&bits),
                };
                self.lists.insert((process, number), found);
            }
        };
        if !timing.unclear.is_empty() {
            let loads = |v: &NodeRef| !is_fixed(v) && !reads(v, &timing.unclear);
            let loaded = values.clone().filter(|(_, v)| loads(v));
            let edges: Vec<String> = timing.unclear.iter().map(|e| e.text(design)).collect();
            add(
                Code::ResetStyle,
                format!("each of {} loads ", edges.join(", ")),
                loaded.map(|(b, _)| b).collect(),
                " like a clock",
            );
        }
        for (i, control) in timing.controls.iter().enumerate() {
            let one = std::slice::from_ref(control);
            let (mut is_reset, mut kept) = (false, Vec::new());
            let (mut outside, mut opposite) = (Vec::new(), Vec::new());
            for (bits, value) in values.clone() {
                let now = timing.loaded(value, Some(i));
                match &**now {
                    Node::Hold => kept.push(bits),
                    Node::Const(_) => is_reset |= !is_fixed(value),
                    _ if reads(now, one) => {}
                    _ => match timing.loaded(value, None) {
                        idle if matches!(**idle, Node::Const(_)) => opposite.push(bits),
                        idle if idle == now => outside.push(bits),
                        _ => {}
                    },
                }
            }
            let edge = control.text(design);
            let after = " like the clock";
            add(Code::ResetStyle, format!("{edge} loads "), outside, after);
            let after = ", which only its other level resets";
            add(Code::ResetStyle, format!("{edge} loads "), opposite, after);
            if is_reset {
                let after = " unchanged, so it acts as an enable";
                add(
                    Code::ResetHold,
                    format!("reset on {edge} leaves "),
                    kept,
                    after,
                );
            }
        }
    }

    /// LRM 4.7: which of the processes of an instance that wait for the same
    /// edge runs first is not defined, so a value that one assigns at once
    /// may or may not be what another one reads.
    pub fn races(&mut self, design: &Design, processes: &[Clocked]) {
        let mut writers: HashMap<SignalId, Vec<&Clocked>> = HashMap::new();
        for p in processes {
            for s in p.blocking.keys() {
                writers.entry(*s).or_default().push(p);
            }
        }
        for reader in processes {
            for (s, read) in &reader.read {
                let writers = writers.get(s).into_iter().flatten();
                for w in writers.filter(|w| w.clock == reader.clock) {
                    let Some(signal) = design[s.instance()].signals.get(s.index()) else {
                        continue;
                    };
                    let mut targets = w.blocking.get(s).into_iter().flatten();
                    let raced = targets.find(|(b, _)| read.within(b.lsb, b.end()).next().is_some());
                    let Some(&(_, span)) = raced else { continue };
                    self.races.entry(span).or_insert_with(|| {
                        let message = format!(
                            "another block reads '{}' on the clock edge that assigns it with '='",
                            signal.name
                        );
                        Diagnostic::new(Code::Race, span, message)
                    });
                }
            }
        }
    }

    /// The findings about a design with the dataflow `df`.
    pub fn finish(self, design: &Design, df: &Dataflow) -> impl Iterator<Item = Diagnostic> {
        let cases = self.cases.into_values().flatten();
        let found = cases.chain(self.races.into_values());
        let mut out: Vec<Diagnostic> = found.collect();
        for ((span, _), list) in self.lists {
            let starts = |b: &SignalBits| {
                let mut drivers = df.drivers_of(b.signal);
                let here = |d: &Driver| d.lsb < b.end() && b.lsb < d.lsb.saturating_add(d.width);
                drivers.any(|d| d.kind == DriverKind::Initial && here(d))
            };
            let is_meant = |b: &SignalBits| match list.code {
                Code::Sensitivity => df.drivers_in(b.signal, b.lsb, b.end()).next().is_some(),
                Code::ResetHold => !starts(b),
                _ => true,
            };
            let bits = list.bits.iter().flat_map(|(s, r)| {
                let ranges = r.iter();
                ranges.map(|(low, end)| SignalBits::new(*s, low, end - low))
            });
            let names: Vec<String> = bits
                .filter(is_meant)
                .filter_map(|b| Some(format!("'{}'", local_name(design, b)?)))
                .collect();
            if !names.is_empty() {
                let message = list.message.join(&names.join(", "));
                out.push(Diagnostic::new(list.code, span, message));
            }
        }
        out.into_iter()
    }
}
