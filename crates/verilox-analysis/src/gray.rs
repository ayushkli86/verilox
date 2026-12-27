// SPDX-License-Identifier: Apache-2.0
use std::collections::{hash_map::Entry, BTreeMap, BTreeSet, HashMap, HashSet};
use std::slice::from_ref;

use verilox_elab::SignalId;

use crate::clock::Clock;
use crate::dataflow::{Dataflow, DriverKind, Origin, Register, Reset};
use crate::follow::{bit_of, End, Term};
use crate::gating::{one_bit, Bit};
use crate::node::{Node, NodeRef};
use crate::select::SignalBits;
use crate::stored::Registers;

/// Most steps from a bit to the number it belongs to.
const STEPS: usize = 256;

/// Most sets of values that conditions choose between.
const CHOICES: usize = 1024;

/// Most registers in a row that only delay the number.
const DELAYS: usize = 8;

/// What a digit belongs to.
#[derive(Clone, Debug, PartialEq)]
enum Number {
    Signal(SignalId),
    Value(NodeRef),
}

#[derive(Clone, Debug, PartialEq)]
enum Digit {
    Const(bool),
    /// A bit, and whether it is inverted.
    Of(Number, u32, bool),
}

/// Bit `at` of `n` past wires and selects.
fn digit(all: &Registers, n: &NodeRef, at: u32) -> Digit {
    let df = all.df;
    let (mut n, mut at, mut not) = (n.clone(), at, false);
    for _ in 0..STEPS {
        let next = match bit_of(&n, at) {
            Term::Const(b) => return Digit::Const(b != not),
            Term::Copy {
                signal,
                bit,
                inverted,
            } => {
                not ^= inverted;
                let root = df.root(signal, bit);
                let driver = df.only_driver(SignalBits::new(root.signal, root.bit, 1));
                if let End::Const(b) = root.end {
                    return Digit::Const(b != not);
                }
                not ^= root.inverted;
                match (root.end, driver) {
                    (End::Logic, Some(d)) if !matches!(d.origin, Origin::Cell { .. }) => {
                        Some((d.value.clone(), root.bit - d.lsb))
                    }
                    _ => {
                        let (signal, bit) = match root.end {
                            End::State(driver) => all.name(driver, (root.signal, root.bit)),
                            _ => (root.signal, root.bit),
                        };
                        return Digit::Of(Number::Signal(signal), bit, not);
                    }
                }
            }
            Term::Logic => inner(&n, at),
        };
        match next {
            Some(next) => (n, at) = next,
            None => break,
        }
    }
    Digit::Of(Number::Value(n), at, not)
}

/// The operand that bit `at` of `n` is a bit of, when `n` only moves bits.
pub(crate) fn inner(n: &NodeRef, at: u32) -> Option<(NodeRef, u32)> {
    match &**n {
        Node::Slice { base, lsb, .. } => Some((base.clone(), lsb.checked_add(at)?)),
        Node::Op { op, args, .. } => match (&**op, args.as_slice()) {
            ("{}", _) => {
                let mut at = at;
                for a in args.iter().rev() {
                    let width = a.width()?;
                    if at < width {
                        return Some((a.clone(), at));
                    }
                    at -= width;
                }
                None
            }
            ("$signed" | "$unsigned", [a]) => Some((a.clone(), at)),
            (">>" | "<<" | "<<<", [a, by]) => {
                let Node::Const(by) = &**by else { return None };
                let by = u32::try_from(by.to_u64()?).ok()?;
                let from = match op.starts_with('<') {
                    true => at.checked_sub(by)?,
                    false => at.checked_add(by)?,
                };
                (from < a.width()?).then(|| (a.clone(), from))
            }
            _ => None,
        },
        _ => None,
    }
}

/// The digits that bit `at` of `n` is the exclusive or of.
fn terms(all: &Registers, n: &NodeRef, at: u32) -> Vec<Digit> {
    let whole = digit(all, n, at);
    if let Digit::Of(Number::Value(v), at, _) = &whole {
        if let Node::Op { op, args, .. } = &**v {
            let digits: Vec<Digit> = match (&**op, args.as_slice()) {
                ("^" | "~^", [_, _]) => {
                    let inside = args.iter().filter(|a| a.width().is_none_or(|w| *at < w));
                    inside.map(|a| digit(all, a, *at)).collect()
                }
                ("^" | "~^", [a]) if *at == 0 && a.width() == Some(2) => {
                    vec![digit(all, a, 0), digit(all, a, 1)]
                }
                _ => return vec![whole],
            };
            let varying = |d: &Digit| !matches!(d, Digit::Const(_));
            return digits.into_iter().filter(varying).collect();
        }
    }
    vec![whole]
}

/// A bit of a register that crosses, as the net that holds it.
struct Place {
    bit: Bit,
    /// Its register among those that cross, and the position in it.
    register: usize,
    at: u32,
}

/// What a set of values, one for each register, is for the bits that cross.
#[derive(PartialEq)]
enum Load {
    /// The registers stay as they are.
    Keep,
    Const(Vec<bool>),
    /// This number in Gray code.
    Gray(Number),
    /// The same bits of another signal.
    Copy(Vec<Bit>),
}

fn load(all: &Registers, places: &[Place], values: &[NodeRef]) -> Option<Load> {
    let digits: Vec<(&Place, Vec<Digit>)> = places
        .iter()
        .map(|p| (p, terms(all, &values[p.register], p.at)))
        .collect();
    let keeps = |(p, d): &(&Place, Vec<Digit>)| match d.as_slice() {
        [Digit::Of(Number::Value(v), _, false)] => matches!(**v, Node::Hold),
        [Digit::Of(Number::Signal(s), at, false)] => (*s, *at) == p.bit,
        _ => false,
    };
    if digits.iter().all(keeps) {
        return Some(Load::Keep);
    }
    let constants = digits.iter().map(|(_, d)| match d.as_slice() {
        [Digit::Const(b)] => Some(*b),
        _ => None,
    });
    if let Some(constants) = constants.collect() {
        return Some(Load::Const(constants));
    }
    let mut number: Option<&Number> = None;
    let mut offset = None;
    let (mut single, mut pairs) = (Vec::new(), Vec::new());
    for (p, digits) in &digits {
        let mut own = Vec::new();
        for d in digits {
            let Digit::Of(of, at, _) = d else {
                return None;
            };
            if *number.get_or_insert(of) != of || *of == Number::Signal(p.bit.0) {
                return None;
            }
            own.push(*at);
        }
        own.sort_unstable();
        let low = match own[..] {
            [low, high] if low + 1 == high => {
                pairs.push(low);
                low
            }
            [at] => {
                single.push(at);
                at
            }
            _ => return None,
        };
        let moved = i64::from(low) - i64::from(p.bit.1);
        if *offset.get_or_insert(moved) != moved {
            return None;
        }
    }
    match (single.as_slice(), number) {
        ([], Some(n)) => Some(Load::Gray(n.clone())),
        ([top], Some(n)) if !pairs.is_empty() && pairs.iter().all(|low| low < top) => {
            Some(Load::Gray(n.clone()))
        }
        (_, Some(Number::Signal(s))) if pairs.is_empty() => {
            Some(Load::Copy(single.iter().map(|at| (*s, *at)).collect()))
        }
        _ => None,
    }
}

/// Whether all numbers are made from one signal, as `n + 1` and `n` are.
fn related(numbers: &[&Number]) -> bool {
    let signals = |n: &Number| match n {
        Number::Signal(s) => vec![*s],
        Number::Value(v) => v.signals(),
    };
    let Some((first, others)) = numbers.split_first() else {
        return false;
    };
    let mut shared = signals(first);
    for n in others {
        let read = signals(n);
        shared.retain(|s| read.contains(s));
    }
    others.is_empty() || !shared.is_empty()
}

/// A condition or a clock as the bit that it copies, and whether that is
/// inverted, when it only does that.
fn copied(df: &Dataflow, n: &NodeRef) -> (NodeRef, bool) {
    let Term::Copy {
        signal,
        bit,
        inverted,
    } = bit_of(n, 0)
    else {
        return (n.clone(), false);
    };
    let root = df.root(signal, bit);
    let source = one_bit((root.signal, root.bit));
    (source, root.inverted != inverted)
}

/// Whether two registers load at the same edges.
fn same_clock(df: &Dataflow, a: &Register, b: &Register) -> bool {
    let of = |c: &Clock| {
        let (source, inverted) = copied(df, &c.value);
        (source, c.edge, inverted)
    };
    a.clock == b.clock || a.clock.as_ref().map(of) == b.clock.as_ref().map(of)
}

/// Whether conditions of two registers are the same.
fn same_conditions(df: &Dataflow, a: &[NodeRef], b: &[NodeRef]) -> bool {
    let same = |(a, b)| a == b || copied(df, a) == copied(df, b);
    a.len() == b.len() && a.iter().zip(b).all(same)
}

/// The value of the wire that `n` is, and in turn of the one it is.
fn driven(df: &Dataflow, n: &NodeRef) -> NodeRef {
    let mut n = n.clone();
    for _ in 0..STEPS {
        let Node::Signal { signal, lsb, width } = *n else {
            break;
        };
        let wire = df.only_driver(SignalBits::new(signal, lsb, width));
        let wire = wire.filter(|d| (d.lsb, d.width) == (lsb, width));
        match wire {
            Some(d) if d.kind == DriverKind::Comb && d.origin != Origin::External => {
                n = d.value.clone();
            }
            _ => break,
        }
    }
    n
}

/// The two sets of values that one condition chooses between.
fn chosen(values: &[NodeRef]) -> Option<[Vec<NodeRef>; 2]> {
    let Some(Node::Mux { cond: shared, .. }) = values.first().map(|v| &**v) else {
        return None;
    };
    let mut out = [Vec::new(), Vec::new()];
    for v in values {
        let Node::Mux {
            cond,
            then_value,
            else_value,
            ..
        } = &**v
        else {
            return None;
        };
        if cond != shared {
            return None;
        }
        out[0].push(then_value.clone());
        out[1].push(else_value.clone());
    }
    Some(out)
}

impl Dataflow {
    /// Whether these bits, as the nets that hold registers, are a number in
    /// Gray code, of which one changes at a time, or one such number in each
    /// element of an array.
    pub(crate) fn is_gray(&self, bits: &BTreeSet<Bit>, all: &Registers) -> bool {
        if self.is_gray_number(bits, all, DELAYS) {
            return true;
        }
        let mut words: BTreeMap<Bit, BTreeSet<Bit>> = BTreeMap::new();
        for b in bits {
            let word = b.1 / self.numbers.word(b.0).max(1);
            words.entry((b.0, word)).or_default().insert(*b);
        }
        let is_gray = |w: &BTreeSet<_>| w.len() > 1 && self.is_gray_number(w, all, DELAYS);
        words.len() > 1 && words.values().all(is_gray)
    }

    fn is_gray_number(&self, bits: &BTreeSet<Bit>, all: &Registers, delays: usize) -> bool {
        let mut registers: Vec<&Register> = Vec::new();
        let mut number_of = HashMap::new();
        let mut places = Vec::new();
        for &bit in bits {
            let root = self.root(bit.0, bit.1);
            let End::State(driver) = root.end else {
                return false;
            };
            let place = match number_of.entry(driver) {
                Entry::Occupied(known) => *known.get(),
                Entry::Vacant(new) => {
                    let Some(r) = all.get(driver) else {
                        return false;
                    };
                    registers.push(r);
                    *new.insert(registers.len() - 1)
                }
            };
            places.push(Place {
                bit,
                register: place,
                at: root.bit - self.drivers[driver].lsb,
            });
        }
        let Some((first, others)) = registers.split_first() else {
            return false;
        };
        let together = |r: &&Register| {
            same_clock(self, r, first) && same_conditions(self, &r.enables, &first.enables)
        };
        if !others.iter().all(together) {
            return false;
        }
        let mut open = vec![registers.iter().map(|r| r.next.clone()).collect::<Vec<_>>()];
        let resets = |r: &Register| -> Vec<Reset> {
            r.async_resets().chain(&r.sync_reset).cloned().collect()
        };
        let resets: Vec<Vec<Reset>> = registers.iter().map(|r| resets(r)).collect();
        for (i, reset) in resets[0].iter().enumerate() {
            let of_all: Vec<NodeRef> = resets
                .iter()
                .filter_map(|r| r.get(i))
                .filter(|r| same_conditions(self, from_ref(&r.when), from_ref(&reset.when)))
                .map(|r| r.value.clone())
                .collect();
            if of_all.len() < registers.len() {
                return false;
            }
            open.push(of_all);
        }
        if resets.iter().any(|r| r.len() != resets[0].len()) {
            return false;
        }
        let mut seen = HashSet::new();
        let mut loads: Vec<Load> = Vec::new();
        while let Some(values) = open.pop() {
            if seen.contains(&values) {
                continue;
            }
            if seen.len() == CHOICES {
                return false;
            }
            let driven: Vec<NodeRef> = values.iter().map(|v| driven(self, v)).collect();
            match chosen(&driven) {
                Some(both) => open.extend(both),
                None => match load(all, &places, &values) {
                    Some(l) if loads.contains(&l) => {}
                    Some(l) => loads.push(l),
                    None => return false,
                },
            }
            seen.insert(values);
        }
        let constants = loads.iter().filter(|l| matches!(l, Load::Const(_)));
        if constants.count() > 1 {
            return false;
        }
        let copies = loads.iter().find_map(|l| match l {
            Load::Copy(from) => Some(from.iter().copied().collect::<BTreeSet<_>>()),
            _ => None,
        });
        match copies {
            None => {
                let numbers = loads.iter().filter_map(|l| match l {
                    Load::Gray(n) => Some(n),
                    _ => None,
                });
                related(&numbers.collect::<Vec<_>>())
            }
            // A register that skips values lets several bits change at once.
            Some(from) => {
                let rest = loads.iter().filter(|l| !matches!(l, Load::Const(_)));
                delays > 0
                    && first.enables.is_empty()
                    && rest.count() == 1
                    && self.all_have_clock_of(&from, first, all)
                    && self.is_gray_number(&from, all, delays - 1)
            }
        }
    }

    /// Whether all `bits` are of registers with the clock of `other`.
    fn all_have_clock_of(&self, bits: &BTreeSet<Bit>, other: &Register, all: &Registers) -> bool {
        bits.iter().all(|b| {
            let r = match self.root(b.0, b.1).end {
                End::State(driver) => all.get(driver),
                _ => None,
            };
            r.is_some_and(|r| same_clock(self, r, other))
        })
    }
}
