// SPDX-License-Identifier: Apache-2.0
//! What clocks are made of: the bits that clock, and the ones that only gate
//! or select them.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use verilox_elab::SignalId;

use crate::clock::Clock;
use crate::cone::{is_state, Front};
use crate::dataflow::{Dataflow, Origin};
use crate::follow::{bit_of, End, Root, Term};
use crate::gray::inner;
use crate::node::{is_replication, Node, NodeRef, LARGE};

pub(crate) type Bit = (SignalId, u32);
pub(crate) type Bits = BTreeSet<Bit>;

/// Most values that are looked at for one clock.
const STEPS: usize = 10_000;

/// How deep they may nest.
const NESTED: u32 = 200;

/// Bits in the widest value that is taken apart.
const WIDE: u32 = 64;

/// Bits `low..end` of a value.
#[derive(Clone)]
pub(crate) struct Part {
    pub value: NodeRef,
    pub low: u32,
    pub end: u32,
}

impl Part {
    fn bit(value: &NodeRef, at: u32) -> Part {
        Part {
            value: value.clone(),
            low: at,
            end: at.saturating_add(1),
        }
    }

    fn all(value: &NodeRef) -> Part {
        Part {
            value: value.clone(),
            low: 0,
            end: u32::MAX,
        }
    }
}

/// The bit of an operand that bit `at` of an operator that extends it reads.
fn extended(n: &NodeRef, at: u32, signed: bool) -> u32 {
    match n.width() {
        Some(w) if signed && w > 0 => at.min(w - 1),
        _ => at,
    }
}

pub(crate) fn one_bit((signal, lsb): Bit) -> NodeRef {
    let width = 1;
    Node::Signal { signal, lsb, width }.into()
}

/// What gates clocks or chooses between them.
#[derive(Clone)]
pub(crate) struct Control {
    pub by: Vec<Part>,
    pub clocks: Bits,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Form {
    And,
    Or,
    #[default]
    Other,
}

impl Form {
    fn not(self) -> Form {
        match self {
            Form::And => Form::Or,
            Form::Or => Form::And,
            Form::Other => Form::Other,
        }
    }
}

/// Bits that a clock comes from.
#[derive(Clone, Default)]
pub(crate) struct Net {
    pub clocks: Bits,
    pub controls: Vec<Control>,
    /// The bit that it is.
    bit: Option<Bit>,
    form: Form,
    /// Whether it is one of several clocks at a time.
    chosen: bool,
    /// The operands of its gate that are bits, or of the gates that it is one
    /// of: those that they take as they are, and inverted.
    plain: Bits,
    inverted: Bits,
    /// What opens the latches in it.
    opened_by: Bits,
    /// What clocks the registers in it.
    clocked_by: Bits,
    /// Whether it is a latch, which most often holds an enable.
    latch: bool,
    /// What its latches store.
    stored: Vec<Part>,
}

impl Net {
    fn of(bit: Bit) -> Net {
        Net {
            clocks: [bit].into(),
            bit: Some(bit),
            plain: [bit].into(),
            ..Net::default()
        }
    }

    /// Whether it can be one of several clocks that a gate of this form joins,
    /// as `a & s` is in `(a & s) | (b & t)`.
    fn is_choice(&self, form: Form) -> bool {
        self.chosen || form != Form::Other && self.form == form.not()
    }

    /// Whether it enables `other`, which is next to it in a gate, because a
    /// latch or register in it waits for that clock. In `(a & r) | (b & s)`,
    /// where `b` clocks `r`, `a` is a clock too.
    fn enables(&self, other: &Net, form: Form) -> bool {
        let is = |by: &Bits| {
            let own = other.bit.is_some_and(|b| by.contains(&b));
            own || !by.is_disjoint(&other.clocks)
        };
        let choice = self.is_choice(form) && other.is_choice(form);
        !other.latch && (is(&self.opened_by) || !choice && is(&self.clocked_by))
    }

    /// Adds what is true of several nets when it is of one.
    fn include(&mut self, other: &Net) {
        self.opened_by.extend(&other.opened_by);
        self.clocked_by.extend(&other.clocked_by);
    }

    fn include_operands(&mut self, other: &Net) {
        self.plain.extend(&other.plain);
        self.inverted.extend(&other.inverted);
    }
}

/// What a bit is made of.
#[derive(Clone)]
enum Made {
    /// It never changes.
    Fixed(bool),
    /// Logic that no clock passes, such as a comparison.
    Logic(Vec<Part>),
    Net(Net),
}

impl Made {
    fn not(self) -> Made {
        match self {
            Made::Fixed(b) => Made::Fixed(!b),
            Made::Logic(parts) => Made::Logic(parts),
            Made::Net(net) => Made::Net(Net {
                form: net.form.not(),
                plain: net.inverted,
                inverted: net.plain,
                ..net
            }),
        }
    }
}

/// An operand of a gate and where it is.
struct Operand {
    made: Made,
    by: Vec<Part>,
}

/// Tells clocks from what gates and selects them.
pub(crate) struct Gating<'a> {
    df: &'a Dataflow,
    /// Clock of each register by its driver.
    pub of_driver: HashMap<usize, &'a Clock>,
    /// Bits that clock something for certain.
    direct: Bits,
    /// How many clocks each bit is in.
    shared: HashMap<Bit, usize>,
    /// Bits that select or enable a clock somewhere.
    controls: HashSet<Bit>,
    /// Whether the clocks that bits are in are being counted: a gate then
    /// stands for all its operands.
    counting: bool,
    made: HashMap<Bit, Made>,
    /// Values that can still be looked at.
    left: usize,
    /// Whether some of the clock was too large to look at.
    cut: bool,
}

impl<'a> Gating<'a> {
    /// For the clocks `all` of a design, each of them once. The bits `named`
    /// are clocks when they come from no logic.
    pub fn new(
        df: &'a Dataflow,
        all: &[NodeRef],
        named: impl IntoIterator<Item = Bit>,
    ) -> Gating<'a> {
        let clocks = df.registers.iter();
        let clocks = clocks.filter_map(|r| Some((r.driver, r.clock.as_ref()?)));
        let mut out = Gating {
            df,
            of_driver: clocks.collect(),
            direct: Bits::new(),
            shared: HashMap::new(),
            controls: HashSet::new(),
            counting: true,
            made: HashMap::new(),
            left: 0,
            cut: false,
        };
        for clock in all {
            let clocks = out.of(clock).clocks;
            if clocks.len() == 1 {
                out.direct.extend(clocks);
                continue;
            }
            for b in clocks {
                *out.shared.entry(b).or_default() += 1;
            }
        }
        for (signal, bit) in named {
            let root = df.root(signal, bit);
            if matches!(root.end, End::Input | End::State(_) | End::Open) {
                out.direct.insert((root.signal, root.bit));
            }
        }
        out.counting = false;
        out.made.clear();
        out
    }

    /// A clock as the bit that it copies, if it does.
    pub fn place(df: &Dataflow, clock: &Clock) -> NodeRef {
        match bit_of(&clock.value, 0) {
            Term::Copy { signal, bit, .. } => {
                let root = df.root(signal, bit);
                one_bit((root.signal, root.bit))
            }
            _ => clock.value.clone(),
        }
    }

    /// The bits that a clock comes from: none when it never changes.
    pub fn of(&mut self, clock: &NodeRef) -> Net {
        (self.left, self.cut) = (STEPS, false);
        let mut made = self.value(clock, 0, 0);
        loop {
            match made {
                _ if self.cut => return self.flat(vec![Part::bit(clock, 0)]),
                Made::Fixed(_) => return Net::default(),
                Made::Logic(parts) => return self.flat(parts),
                Made::Net(net) if net.stored.is_empty() => return net,
                // A latch passes on a clock or holds back an enable.
                Made::Net(mut net) => {
                    net.latch = false;
                    let stored = std::mem::take(&mut net.stored);
                    let (by, itself) = (vec![Part::bit(clock, 0)], net.bit);
                    let mut all = vec![Operand {
                        made: Made::Net(net),
                        by,
                    }];
                    for p in stored {
                        let made = self.value(&p.value, p.low, 0);
                        all.push(Operand { made, by: vec![p] });
                    }
                    made = self.gate(Form::Other, all);
                    if let Made::Net(net) = &mut made {
                        net.bit = itself;
                    }
                }
            }
        }
    }

    /// All that `parts` come from, when they are not taken apart.
    fn flat(&self, parts: Vec<Part>) -> Net {
        let mut front = Front::default();
        for p in &parts {
            self.df.read_by(&p.value, (p.low, p.end), &mut front);
        }
        let (ends, _) = self.df.ends(&mut front, &BTreeSet::new());
        let mut clocks: Bits = ends
            .iter()
            .flat_map(|(s, r)| r.iter().flat_map(|(a, b)| a..b).map(|b| (*s, b)))
            .collect();
        if !self.counting {
            let best = clocks.iter().map(|b| self.rank_of(b)).max();
            clocks.retain(|b| Some(self.rank_of(b)) == best);
        }
        Net {
            controls: vec![Control {
                by: parts,
                clocks: clocks.clone(),
            }],
            clocks,
            ..Net::default()
        }
    }

    fn value(&mut self, n: &NodeRef, at: u32, nested: u32) -> Made {
        if self.left == 0 || nested > NESTED || n.size() > LARGE {
            self.cut = true;
            return Made::Logic(vec![Part::bit(n, at)]);
        }
        self.left -= 1;
        match bit_of(n, at) {
            Term::Const(b) => Made::Fixed(b),
            Term::Copy {
                signal,
                bit,
                inverted,
            } => {
                let root = self.df.root(signal, bit);
                let (made, inverted) = match root.end {
                    End::Const(b) => (Made::Fixed(b), inverted),
                    _ => (self.bit(root, nested + 1), inverted != root.inverted),
                };
                match inverted {
                    true => made.not(),
                    false => made,
                }
            }
            Term::Logic => self.logic(n, at, nested + 1),
        }
    }

    /// Whether any bit of a condition is 1.
    fn truth(&mut self, n: &NodeRef, nested: u32) -> Made {
        match n.width() {
            Some(1) => self.value(n, 0, nested),
            Some(w) if w <= WIDE => {
                let all = self.operands([n], nested);
                self.gate(Form::Or, all)
            }
            _ => Made::Logic(vec![Part::all(n)]),
        }
    }

    fn operand(&mut self, n: &NodeRef, at: u32, nested: u32) -> Operand {
        Operand {
            made: self.value(n, at, nested),
            by: vec![Part::bit(n, at)],
        }
    }

    /// Every bit of some values.
    fn operands<'n>(
        &mut self,
        all: impl IntoIterator<Item = &'n NodeRef>,
        nested: u32,
    ) -> Vec<Operand> {
        let mut out = Vec::new();
        for n in all {
            match n.width() {
                Some(w) if w <= WIDE => {
                    out.extend((0..w).map(|at| self.operand(n, at, nested)));
                }
                _ => out.push(Operand {
                    made: Made::Logic(vec![Part::all(n)]),
                    by: vec![Part::all(n)],
                }),
            }
        }
        out
    }

    /// What makes a bit where the copies of it end.
    fn bit(&mut self, root: Root, nested: u32) -> Made {
        let bit = (root.signal, root.bit);
        let mut net = Net::of(bit);
        let latch = match root.end {
            End::State(driver) => {
                let clock = self.of_driver.get(&driver).map(|c| bit_of(&c.value, 0));
                if let Some(Term::Copy { signal, bit, .. }) = clock {
                    let root = self.df.root(signal, bit);
                    net.clocked_by.insert((root.signal, root.bit));
                }
                return Made::Net(net);
            }
            End::Latch(driver) => Some(driver),
            End::Logic => None,
            End::Input | End::Open | End::Const(_) => return Made::Net(net),
        };
        if let Some(known) = self.made.get(&bit) {
            return known.clone();
        }
        // Stands for the bit in a loop.
        self.made.insert(bit, Made::Net(net));
        let mut made = match latch {
            Some(driver) => self.latch(driver, root.bit, nested),
            None => self.driven(bit, nested),
        };
        if let Made::Net(net) = &mut made {
            net.bit = Some(bit);
            net.plain.insert(bit);
        }
        match self.cut {
            true => self.made.remove(&bit),
            false => self.made.insert(bit, made.clone()),
        };
        made
    }

    /// A latch is made by what opens it, until nothing else is a clock.
    fn latch(&mut self, driver: usize, bit: u32, nested: u32) -> Made {
        let d = &self.df.drivers[driver];
        let at = bit - d.lsb;
        if d.value.size() > LARGE {
            return Made::Logic(vec![Part::bit(&d.value, at)]);
        }
        let (mut conds, mut stored) = (Vec::new(), Vec::new());
        let mut open = vec![&d.value];
        while let Some(n) = open.pop() {
            match &**n {
                Node::Mux {
                    cond,
                    then_value,
                    else_value,
                    ..
                } => {
                    let made = self.truth(cond, nested);
                    let by = vec![Part::all(cond)];
                    conds.push(Operand { made, by });
                    open.extend([else_value, then_value]);
                }
                Node::Hold | Node::Const(_) => {}
                _ => stored.push(Part::bit(n, at)),
            }
        }
        let mut opened_by = Bits::new();
        for c in &conds {
            if let Made::Net(net) = &c.made {
                opened_by.extend(&net.clocks);
                opened_by.extend(net.bit);
            }
        }
        match self.gate(Form::Other, conds) {
            Made::Net(net) => Made::Net(Net {
                clocks: net.clocks,
                controls: net.controls,
                opened_by,
                latch: true,
                stored,
                ..Net::default()
            }),
            Made::Logic(mut parts) => {
                parts.append(&mut stored);
                Made::Logic(parts)
            }
            Made::Fixed(_) => Made::Logic(stored),
        }
    }

    /// The value of a bit that logic, a black box or several drivers make.
    fn driven(&mut self, bit: Bit, nested: u32) -> Made {
        let df = self.df;
        let mut all = Vec::new();
        for (_, d, ..) in df.drivers_in(bit.0, bit.1, bit.1.saturating_add(1)) {
            let made = match &d.origin {
                Origin::External => Made::Net(Net::of(bit)),
                _ if is_state(d) => Made::Net(Net::of(bit)),
                Origin::Cell { .. } => {
                    let inputs = self.operands(d.value.operands(), nested);
                    match self.gate(Form::Other, inputs) {
                        // An oscillator, for example.
                        Made::Fixed(_) => Made::Net(Net::of(bit)),
                        made => made,
                    }
                }
                _ => self.value(&d.value, bit.1 - d.lsb, nested),
            };
            let by = vec![Part::bit(&one_bit(bit), 0)];
            all.push(Operand { made, by });
        }
        match all.len() {
            1 => all.remove(0).made,
            _ => self.choice(None, all),
        }
    }

    fn logic(&mut self, n: &NodeRef, at: u32, nested: u32) -> Made {
        if let Some((n, at)) = inner(n, at) {
            return self.value(&n, at, nested);
        }
        match &**n {
            Node::Mux { .. } => {
                let mut open = Vec::new();
                let mut last = n;
                while let Node::Mux {
                    cond,
                    then_value,
                    else_value,
                    ..
                } = &**last
                {
                    open.push((cond, then_value, else_value));
                    last = else_value;
                }
                let mut made = self.value(last, at, nested);
                for (cond, then, other) in open.into_iter().rev() {
                    let by = vec![Part::bit(other, at)];
                    let other = Operand { made, by };
                    let cond = Operand {
                        made: self.truth(cond, nested),
                        by: vec![Part::all(cond)],
                    };
                    let then = self.operand(then, at, nested);
                    made = self.mux(cond, then, other);
                }
                made
            }
            Node::Dynamic {
                signal,
                index,
                stride,
                bias,
                ..
            } => {
                let width = self.df.numbers.width(*signal);
                let all = Node::Signal {
                    signal: *signal,
                    lsb: 0,
                    width,
                };
                self.selected(&all.into(), width, index, (*stride, *bias), at, nested)
            }
            Node::Select {
                base,
                index,
                stride,
                bias,
                ..
            } => match base.width() {
                Some(width) => self.selected(base, width, index, (*stride, *bias), at, nested),
                None => Made::Logic(vec![Part::bit(n, at)]),
            },
            Node::Op {
                op, args, signed, ..
            } => match (&**op, args.as_slice()) {
                ("~", [a]) => self.value(a, extended(a, at, *signed), nested).not(),
                ("!", [a]) => self.truth(a, nested).not(),
                ("|", [a]) => self.truth(a, nested),
                ("&", [_]) => {
                    let all = self.operands(args, nested);
                    self.gate(Form::And, all)
                }
                ("^" | "~^", [_]) => {
                    let all = self.operands(args, nested);
                    self.gate(Form::Other, all)
                }
                ("^" | "~^", [_, _]) => {
                    let one = |n| self.operand(n, extended(n, at, *signed), nested);
                    let all = args.iter().map(one).collect();
                    self.gate(Form::Other, all)
                }
                (op @ ("&" | "|" | "&&" | "||"), [_, _]) => {
                    let (mut open, mut all) = (vec![(n, at)], Vec::new());
                    while let Some((n, at)) = open.pop() {
                        match &**n {
                            Node::Op {
                                op: o,
                                args,
                                width,
                                signed,
                            } if o == op && at < *width && args.len() == 2 => {
                                let below = args.iter().map(|a| match op.len() {
                                    1 => (a, extended(a, at, *signed)),
                                    _ => (a, 0),
                                });
                                open.extend(below);
                            }
                            _ if op.len() == 1 => all.push(self.operand(n, at, nested)),
                            _ => all.push(Operand {
                                made: self.truth(n, nested),
                                by: vec![Part::all(n)],
                            }),
                        }
                    }
                    let and = op.starts_with('&');
                    self.gate(if and { Form::And } else { Form::Or }, all)
                }
                (op, [a]) if is_replication(op) => match a.width() {
                    Some(w) if w > 0 => self.value(a, at % w, nested),
                    _ => Made::Logic(vec![Part::bit(n, at)]),
                },
                _ => Made::Logic(vec![Part::bit(n, at)]),
            },
            Node::Const(_) => Made::Fixed(false),
            _ => Made::Logic(vec![Part::bit(n, at)]),
        }
    }

    /// Bit `at` of the parts of `base` that an index selects.
    fn selected(
        &mut self,
        base: &NodeRef,
        width: u32,
        index: &NodeRef,
        (stride, bias): (i64, i64),
        at: u32,
        nested: u32,
    ) -> Made {
        let step = stride.saturating_abs().max(1);
        let first = i64::from(at).saturating_add(bias).rem_euclid(step);
        let next = |b: &i64| b.checked_add(step);
        let bits = std::iter::successors(Some(first), next).take_while(|b| *b < width.into());
        let bits: Vec<i64> = bits.take(self.left + 1).collect();
        if bits.len() > self.left {
            return Made::Logic(vec![Part::all(base), Part::all(index)]);
        }
        let bits = bits.into_iter().filter_map(|b| u32::try_from(b).ok());
        let all = bits.map(|b| self.operand(base, b, nested)).collect();
        let by = Operand {
            made: self.truth(index, nested),
            by: vec![Part::all(index)],
        };
        self.choice(Some(by), all)
    }

    fn mux(&mut self, cond: Operand, then: Operand, other: Operand) -> Made {
        let not = |o: Operand| Operand {
            made: o.made.not(),
            ..o
        };
        match (&cond.made, &then.made, &other.made) {
            (Made::Fixed(true), ..) => then.made,
            (Made::Fixed(false), ..) => other.made,
            (_, Made::Fixed(a), Made::Fixed(b)) if a == b => then.made,
            (_, Made::Fixed(a), Made::Fixed(_)) => match a {
                true => cond.made,
                false => cond.made.not(),
            },
            (_, Made::Fixed(true), _) => self.gate(Form::Or, vec![cond, other]),
            (_, Made::Fixed(false), _) => self.gate(Form::And, vec![not(cond), other]),
            (_, _, Made::Fixed(true)) => self.gate(Form::Or, vec![not(cond), then]),
            (_, _, Made::Fixed(false)) => self.gate(Form::And, vec![cond, then]),
            _ => self.choice(Some(cond), vec![then, other]),
        }
    }

    /// One of `all` at a time, as `by` says.
    fn choice(&mut self, by: Option<Operand>, all: Vec<Operand>) -> Made {
        let (mut nets, mut logic) = (Vec::new(), Vec::new());
        let mut fixed = false;
        for o in all {
            match o.made {
                Made::Fixed(b) => fixed = b,
                Made::Logic(mut parts) => logic.append(&mut parts),
                Made::Net(net) => nets.push((net, o.by)),
            }
        }
        if let Some(by) = by {
            logic.extend(by.by);
            if let Made::Net(net) = by.made {
                let clock = net.bit.filter(|b| self.direct.contains(b));
                self.controls
                    .extend(net.bit.filter(|_| self.counting && clock.is_none()));
                // A clock that selects makes edges of its own.
                if clock.is_some() && !nets.is_empty() {
                    nets.push((net, Vec::new()));
                }
            }
        }
        if nets.is_empty() {
            return match logic.is_empty() {
                true => Made::Fixed(fixed),
                false => Made::Logic(logic),
            };
        }
        let mut out = Net {
            chosen: true,
            ..Net::default()
        };
        for (net, _) in nets {
            out.include(&net);
            out.clocks.extend(net.clocks);
            out.controls.extend(net.controls);
            out.stored.extend(net.stored);
        }
        self.control(&mut out, logic);
        Made::Net(out)
    }

    /// Notes that `by` gates or selects the clocks of `net`.
    fn control(&self, net: &mut Net, by: Vec<Part>) {
        if !self.counting && !by.is_empty() {
            let clocks = net.clocks.clone();
            net.controls.push(Control { by, clocks });
        }
    }

    /// How likely it is that a bit is a clock.
    fn rank_of(&self, bit: &Bit) -> (u8, usize) {
        if self.direct.contains(bit) {
            return (2, 0);
        }
        let shared = self.shared.get(bit).copied().unwrap_or(0);
        (u8::from(!self.controls.contains(bit)), shared)
    }

    fn rank(&self, net: &Net) -> (u8, usize) {
        let own = net.bit.map(|b| self.rank_of(&b));
        match own {
            _ if net.latch => (0, 0),
            Some(rank) if rank.0 == 0 => rank,
            _ => {
                let all = net.clocks.iter().map(|b| self.rank_of(b));
                all.max().unwrap_or_default()
            }
        }
    }

    /// Joins operands that a bit chooses between, as in
    /// `(a & s) | (b & ~s)`.
    fn join(&mut self, form: Form, nets: &mut Vec<(Net, Vec<Part>)>) {
        // Operands that take a bit as it is, and those that invert it.
        let mut takes: BTreeMap<Bit, [Vec<usize>; 2]> = BTreeMap::new();
        for (i, (net, _)) in nets.iter().enumerate() {
            if net.is_choice(form) {
                for b in net.plain.symmetric_difference(&net.inverted) {
                    let inverted = usize::from(net.inverted.contains(b));
                    takes.entry(*b).or_default()[inverted].push(i);
                }
            }
        }
        takes.retain(|b, by| {
            let clock = self.direct.contains(b);
            !clock && by.iter().all(|of| !of.is_empty())
        });
        if takes.is_empty() {
            return;
        }
        // The first operand of the group that each one is in.
        let mut group: Vec<usize> = (0..nets.len()).collect();
        for by in takes.values() {
            let all: BTreeSet<usize> = by.iter().flatten().map(|i| group[*i]).collect();
            let joins = group.iter_mut().filter(|g| all.contains(g));
            joins.for_each(|g| *g = all.first().copied().unwrap_or(*g));
        }
        let mut groups: BTreeMap<usize, Vec<_>> = BTreeMap::new();
        for (net, g) in std::mem::take(nets).into_iter().zip(&group) {
            groups.entry(*g).or_default().push(net);
        }
        for (g, all) in groups {
            let selects = takes.iter().filter(|(_, by)| group[by[0][0]] == g);
            let selects: Bits = selects.map(|(b, _)| *b).collect();
            let clocks = all.iter().flat_map(|(net, _)| &net.clocks);
            let clocks: Bits = clocks.filter(|b| !selects.contains(b)).copied().collect();
            if selects.is_empty() || clocks.is_empty() {
                nets.extend(all);
                continue;
            }
            if self.counting {
                self.controls.extend(&selects);
            }
            let mut out = Net {
                clocks,
                form: form.not(),
                chosen: true,
                ..Net::default()
            };
            let mut by = Vec::new();
            for (net, mut parts) in all {
                out.include(&net);
                out.include_operands(&net);
                out.controls.extend(net.controls);
                out.stored.extend(net.stored);
                by.append(&mut parts);
            }
            let selects = selects.into_iter().map(|b| Part::bit(&one_bit(b), 0));
            self.control(&mut out, selects.collect());
            nets.push((out, by));
        }
    }

    /// What comes out of a gate: the clock among its operands, or all of
    /// them when nothing tells which one it is.
    fn gate(&mut self, form: Form, all: Vec<Operand>) -> Made {
        let stops = |m: &Made| match (form, m) {
            (Form::And, Made::Fixed(false)) => Some(false),
            (Form::Or, Made::Fixed(true)) => Some(true),
            _ => None,
        };
        if let Some(fixed) = all.iter().find_map(|o| stops(&o.made)) {
            return Made::Fixed(fixed);
        }
        let (mut nets, mut enables) = (Vec::new(), Vec::new());
        for o in all {
            match o.made {
                Made::Fixed(_) => {}
                Made::Logic(mut parts) => enables.append(&mut parts),
                Made::Net(net) => nets.push((net, o.by)),
            }
        }
        if nets.is_empty() {
            return match enables.is_empty() {
                true => Made::Fixed(form == Form::And),
                false => Made::Logic(enables),
            };
        }
        if nets.len() == 1 && enables.is_empty() {
            return Made::Net(nets.remove(0).0);
        }
        let waits = |i: usize| {
            let net = &nets[i].0;
            let mut others = nets.iter().enumerate().filter(|(j, _)| *j != i);
            let any = !net.opened_by.is_empty() || !net.clocked_by.is_empty();
            any && others.any(|(_, (other, _))| net.enables(other, form))
        };
        let waits: Vec<bool> = (0..nets.len()).map(waits).collect();
        if waits.contains(&false) {
            for i in (0..nets.len()).rev().filter(|i| waits[*i]) {
                let (net, by) = nets.remove(i);
                enables.extend(by);
                self.controls.extend(net.bit.filter(|_| self.counting));
            }
            // What an enable waits for is a clock for certain.
            if let ([(net, _)], true) = (nets.as_slice(), waits.contains(&true)) {
                if self.counting && net.clocks.len() == 1 {
                    self.direct.extend(&net.clocks);
                }
            }
        }
        if form != Form::Other {
            self.join(form, &mut nets);
        }
        let ranks: Vec<_> = nets.iter().map(|(n, _)| self.rank(n)).collect();
        let best = ranks.iter().copied().max().unwrap_or_default();
        let clocks = || {
            let clocks = nets.iter().zip(&ranks);
            clocks.filter(|(_, r)| self.counting || r.0 > 0)
        };
        let chosen = clocks().count() > 1 && clocks().all(|((n, _), _)| n.is_choice(form));
        let mut out = Net {
            form,
            ..Net::default()
        };
        let (mut winners, mut parts) = (0, Vec::new());
        for ((net, by), rank) in nets.into_iter().zip(ranks) {
            out.include(&net);
            if chosen || net.form == form && !net.chosen || net.form == Form::Other {
                out.include_operands(&net);
            } else if let Some(bit) = net.bit {
                let of = match net.plain.contains(&bit) {
                    true => &mut out.plain,
                    false => &mut out.inverted,
                };
                of.insert(bit);
            }
            if self.counting || rank == best || chosen && rank.0 > 0 {
                out.chosen |= net.chosen;
                out.clocks.extend(&net.clocks);
                out.controls.extend(net.controls);
                out.stored.extend(net.stored);
                winners += 1;
                parts.extend(by);
            } else {
                enables.extend(by);
            }
        }
        if form == Form::Other {
            let both: Bits = out.plain.union(&out.inverted).copied().collect();
            (out.plain, out.inverted) = (both.clone(), both);
        }
        out.chosen &= winners == 1;
        out.chosen |= chosen;
        self.control(&mut out, enables);
        if winners > 1 && !chosen {
            // Any of them can be what gates the others.
            self.control(&mut out, parts);
        }
        Made::Net(out)
    }
}
