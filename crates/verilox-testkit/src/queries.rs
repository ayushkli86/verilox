// SPDX-License-Identifier: Apache-2.0
//! Rules between two answers of the dataflow of one design: what fixed
//! inputs, stop points and clocks that count as one may change in a cone or
//! a list of crossings.

use std::collections::BTreeSet;

use verilox_analysis::{Dataflow, Driver, DriverKind, Node, Origin, SignalBits};
use verilox_const::LogicVec;
use verilox_elab::{Design, SignalId};

use crate::evaluate::Random;

type Bits = BTreeSet<(SignalId, u32)>;

/// Signals that are looked at in each design.
const LOOKED_AT: usize = 200;

/// Bits of a signal that are looked at, as queues have no end.
const BITS: u32 = 1024;

fn split(bits: &[SignalBits]) -> impl Iterator<Item = (SignalId, u32)> + '_ {
    let one = |b: &SignalBits| {
        let (signal, end) = (b.signal, b.lsb.saturating_add(b.width).min(BITS));
        (b.lsb..end).map(move |i| (signal, i))
    };
    bits.iter().flat_map(one)
}

fn cone(df: &Dataflow, of: SignalBits, stop: &BTreeSet<SignalId>) -> Bits {
    split(&df.fan_in_bits(of, stop).bits).collect()
}

fn names(design: &Design, bits: &Bits) -> String {
    let names = bits
        .iter()
        .map(|&(s, b)| SignalBits::new(s, b, 1).name(design));
    names.take(5).collect::<Vec<_>>().join(", ")
}

/// At most `count` of the items, in their order.
fn some<T>(r: &mut Random, mut items: Vec<T>, count: usize) -> Vec<T> {
    let all = items.len().max(1) as u32;
    if items.len() > count {
        items.retain(|_| r.below(all) < count as u32);
    }
    items
}

fn driven(df: &Dataflow) -> Vec<SignalBits> {
    let small = |d: &&Driver| d.width > 0 && d.lsb.saturating_add(d.width) <= BITS;
    let drivers = df.drivers.iter().filter(small);
    drivers
        .map(|d| SignalBits::new(d.signal, d.lsb, d.width))
        .collect()
}

/// Checks the rules on some signals of a design that `seed` chooses.
pub fn answers_agree(design: &Design, df: &Dataflow, seed: u32) -> Result<(), String> {
    let mut r = Random(seed);
    let looked_at = some(&mut r, driven(df), LOOKED_AT);
    bits_add_up(design, df, &looked_at)?;
    stops_shorten(design, df, &mut r, &looked_at)?;
    held_inputs_remove(design, df, &mut r, &looked_at)?;
    held_bits_read_nothing(design, df, &mut r, &looked_at)?;
    joined_clocks_remove(design, df, &mut r)
}

/// The cone of a signal is what the cones of its bits have together.
fn bits_add_up(design: &Design, df: &Dataflow, looked_at: &[SignalBits]) -> Result<(), String> {
    let none = BTreeSet::new();
    for of in looked_at {
        let bits = (of.lsb..of.lsb + of.width).map(|b| SignalBits::new(of.signal, b, 1));
        let parts: Bits = bits.flat_map(|b| cone(df, b, &none)).collect();
        let whole = cone(df, *of, &none);
        if parts != whole {
            let (more, less) = (&whole - &parts, &parts - &whole);
            return Err(format!(
                "cone of {}: only as a whole [{}], only of its bits [{}]",
                of.name(design),
                names(design, &more),
                names(design, &less)
            ));
        }
    }
    Ok(())
}

/// A cone up to some signals and the cones of those are the full cone.
fn stops_shorten(
    design: &Design,
    df: &Dataflow,
    r: &mut Random,
    looked_at: &[SignalBits],
) -> Result<(), String> {
    let comb = |s: SignalId| {
        let mut drivers = df.drivers_of(s);
        drivers.all(|d| d.kind == DriverKind::Comb && d.origin != Origin::External)
    };
    let wires: Vec<SignalId> = looked_at.iter().map(|b| b.signal).collect();
    let wires = wires.into_iter().filter(|s| comb(*s)).collect();
    let stop: BTreeSet<SignalId> = some(r, wires, 8).into_iter().collect();
    let none = BTreeSet::new();
    for of in looked_at {
        let short = cone(df, *of, &stop);
        let mut joined = Bits::new();
        for (s, b) in short {
            let bit = SignalBits::new(s, b, 1);
            if stop.contains(&s) && df.drivers_of_bits(bit).next().is_some() {
                joined.append(&mut cone(df, bit, &none));
            } else {
                joined.insert((s, b));
            }
        }
        let full = cone(df, *of, &none);
        if joined != full {
            let stops: Vec<String> = stop
                .iter()
                .map(|s| SignalBits::all(*s).name(design))
                .collect();
            let (more, less) = (&joined - &full, &full - &joined);
            return Err(format!(
                "cone of {} with stops {stops:?}: too many [{}], missing [{}]",
                of.name(design),
                names(design, &more),
                names(design, &less)
            ));
        }
    }
    Ok(())
}

/// Fixed inputs only take bits out of cones, and fixing them one after the
/// other is the same as at once.
fn held_inputs_remove(
    design: &Design,
    df: &Dataflow,
    r: &mut Random,
    looked_at: &[SignalBits],
) -> Result<(), String> {
    let external = df
        .drivers
        .iter()
        .filter(|d| d.origin == Origin::External && d.width > 0);
    let inputs: Vec<SignalBits> = external
        .map(|d| SignalBits::new(d.signal, d.lsb, d.width))
        .collect();
    let mut held: Vec<(SignalBits, LogicVec)> = Vec::new();
    for bits in some(r, inputs, 6) {
        let bit = SignalBits::new(bits.signal, bits.lsb + r.below(bits.width), 1);
        let value = LogicVec::from_u64(1, r.below(2).into(), false);
        held.push((bit, value));
    }
    let (first, second) = held.split_at(held.len() / 2);
    let once = df.with_constants(&held);
    let twice = df.with_constants(first).with_constants(second);
    let none = BTreeSet::new();
    let held_names = || {
        let one = |(b, v): &(SignalBits, LogicVec)| {
            format!("{} = {}", b.name(design), v.to_binary_string())
        };
        held.iter().map(one).collect::<Vec<_>>().join(", ")
    };
    // A latch that is always open is no end of a cone, and one that never
    // opens has no value, but keeps the one that it got before.
    let latches = df.latches.len() == once.latches.len();
    for of in looked_at {
        let (before, after) = (cone(df, *of, &none), cone(&once, *of, &none));
        if latches && !after.is_subset(&before) {
            return Err(format!(
                "cone of {} with {} has [{}] too",
                of.name(design),
                held_names(),
                names(design, &(&after - &before))
            ));
        }
        if after != cone(&twice, *of, &none) {
            let twice = cone(&twice, *of, &none);
            return Err(format!(
                "cone of {} with {}: only at once [{}], only one by one [{}]",
                of.name(design),
                held_names(),
                names(design, &(&after - &twice)),
                names(design, &(&twice - &after))
            ));
        }
    }
    let pairs = once.drivers.iter().zip(&twice.drivers);
    for (a, b) in pairs.filter(|_| df.latches.is_empty()) {
        let constants = [a, b].map(|d| matches!(&*d.value, Node::Const(_)));
        if (constants[0] || constants[1]) && a.value != b.value {
            let of = SignalBits::new(a.signal, a.lsb, a.width).name(design);
            return Err(format!(
                "{of} with {} is {:?} at once and {:?} one by one",
                held_names(),
                a.value,
                b.value
            ));
        }
    }
    let registers = |df: &Dataflow| df.registers.iter().map(|r| r.driver).collect::<Vec<_>>();
    match registers(&once) == registers(&twice) {
        true => Ok(()),
        false => Err(format!("registers with {} differ", held_names())),
    }
}

/// A fixed bit has no cone, whatever drives it.
fn held_bits_read_nothing(
    design: &Design,
    df: &Dataflow,
    r: &mut Random,
    looked_at: &[SignalBits],
) -> Result<(), String> {
    for of in some(r, looked_at.to_vec(), 2) {
        let bit = SignalBits::new(of.signal, of.lsb + r.below(of.width), 1);
        let value = LogicVec::from_u64(1, r.below(2).into(), false);
        let held = df.with_constants(&[(bit, value)]);
        let left = cone(&held, bit, &BTreeSet::new());
        if !left.is_empty() {
            return Err(format!(
                "cone of {}, which is fixed, has [{}]",
                bit.name(design),
                names(design, &left)
            ));
        }
    }
    Ok(())
}

/// Two clocks that count as one only remove crossings between them.
fn joined_clocks_remove(design: &Design, df: &Dataflow, r: &mut Random) -> Result<(), String> {
    let clocks: BTreeSet<SignalBits> = df
        .clock_domains(&[])
        .into_iter()
        .flat_map(|d| d.clocks)
        .collect();
    let clocks = some(r, clocks.into_iter().collect(), 2);
    let [a, b, ..] = clocks.as_slice() else {
        return Ok(());
    };
    type Pair = ((SignalId, u32), (SignalId, u32));
    let pairs = |same: &[Vec<SignalBits>], only_between: bool| -> BTreeSet<Pair> {
        let mut out = BTreeSet::new();
        for c in df.clock_crossings(design, same) {
            let has = |clocks: &[SignalBits]| clocks.contains(a) || clocks.contains(b);
            if only_between && has(&c.from_clocks) && has(&c.to_clocks) {
                continue;
            }
            for from in split(&c.from) {
                out.extend(split(&c.to).map(|to| (from, to)));
            }
        }
        out
    };
    let same = [vec![*a, *b]];
    for c in df.clock_crossings(design, &same) {
        let mut clocks = c.from_clocks.iter().chain(&c.to_clocks);
        if clocks.all(|c| c == a || c == b) {
            return Err(format!(
                "{} and {} as one clock still cross to {}",
                a.name(design),
                b.name(design),
                names(design, &split(&c.to).collect())
            ));
        }
    }
    let joined = pairs(&same, false);
    let text = |pairs: BTreeSet<Pair>| {
        let first = pairs.into_iter().next();
        first.map(|(from, to)| names(design, &[from, to].into_iter().collect()))
    };
    let (new, lost) = (&joined - &pairs(&[], false), &pairs(&[], true) - &joined);
    match new.is_empty() && lost.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "with {} and {} as one clock: new crossing {:?}, lost crossing {:?}",
            a.name(design),
            b.name(design),
            text(new),
            text(lost)
        )),
    }
}
