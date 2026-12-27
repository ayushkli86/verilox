// SPDX-License-Identifier: Apache-2.0
//! Random modules and the values that their dataflow gives.

#![allow(clippy::unwrap_used, clippy::panic)] // every function here is test code

use std::cell::RefCell;
use std::collections::HashMap;

use verilox_analysis::{analyze, Dataflow, Node, NodeRef};
use verilox_const::LogicVec;
use verilox_diag::{has_errors, Diagnostic, Severity};
use verilox_elab::{elaborate, Design, Instance, Options, SignalId};
use verilox_hir::internal::{library, Input};
use verilox_hir::Library;
use verilox_span::SourceDb;
use verilox_syntax::{parse, preprocess, ParseOptions};

/// A generator that gives the same numbers for the same seed everywhere.
pub struct Random(pub u32);

impl Random {
    /// A number from 0 to `n - 1`.
    pub fn below(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }

    /// One of the texts.
    pub fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len() as u32) as usize]
    }
}

/// The number in the environment variable `name`, or `default`.
pub fn number(name: &str, default: u32) -> u32 {
    let given = std::env::var(name).ok();
    given.map_or(default, |v| v.parse().unwrap())
}

/// A design, its dataflow and where they come from.
pub struct Built {
    /// The design.
    pub design: Design,
    /// Its dataflow.
    pub df: Dataflow,
    library: Library,
}

impl Built {
    /// The design in `text`, or the errors in it.
    pub fn new(text: String) -> Result<Built, String> {
        let mut db = SourceDb::new();
        let file = db.add("random.sv", text);
        let pp = preprocess(&mut db, file, &verilox_syntax::Options::default());
        let tree = parse(&db, &pp, &ParseOptions::default());
        let input = Input {
            file,
            pp: &pp,
            parse: &tree,
            library: false,
        };
        let library = library(&[input]);
        let design = elaborate(&library, &Options::default());
        let df = analyze(&design);
        let all = pp.diagnostics.iter().chain(&tree.diagnostics);
        let all = all.chain(&design.diagnostics);
        let errors = all.filter(|d| d.severity() == Severity::Error);
        let errors: Vec<String> = errors.map(|d| d.render(&db)).collect();
        match errors.is_empty() {
            true => Ok(Built {
                design,
                df,
                library,
            }),
            false => Err(errors.join("\n")),
        }
    }

    /// The design written as elaborated Verilog.
    pub fn elaborated(&self) -> Result<String, String> {
        let out = verilox_codegen::emit_elaborated(&self.design, &self.library);
        complete(out.text, &out.diagnostics)
    }

    /// The design written as RTLIL.
    pub fn rtlil(&self) -> Result<String, String> {
        let out = verilox_codegen::emit_rtlil(&self.design);
        complete(out.text, &out.diagnostics)
    }
}

fn complete(text: String, diagnostics: &[Diagnostic]) -> Result<String, String> {
    match has_errors(diagnostics) {
        true => Err(format!("{diagnostics:?}")),
        false => Ok(text),
    }
}

/// The signal `name` of the instance that `id` is in.
pub fn signal(inst: &Instance, id: SignalId, name: &str) -> SignalId {
    let index = inst.signals.iter().position(|s| s.name == name);
    SignalId::new(id.instance(), index.unwrap())
}

/// Values of the dataflow while some signals have the given ones.
pub struct Values<'a> {
    df: &'a Dataflow,
    signals: RefCell<HashMap<SignalId, LogicVec>>,
    known: RefCell<HashMap<NodeRef, LogicVec>>,
}

impl<'a> Values<'a> {
    /// Nothing but `given` and what follows from it.
    pub fn new(df: &'a Dataflow, given: &[(SignalId, LogicVec)]) -> Values<'a> {
        Values {
            df,
            signals: RefCell::new(given.iter().cloned().collect()),
            known: RefCell::default(),
        }
    }

    /// The value that the drivers of `s` give it.
    pub fn signal(&self, s: SignalId) -> LogicVec {
        if let Some(v) = self.signals.borrow().get(&s) {
            return v.clone();
        }
        let width = self.df.drivers_of(s).map(|d| d.lsb + d.width).max();
        let mut out = LogicVec::xs(width.unwrap_or_else(|| panic!("no driver of {s:?}")));
        // What a signal has of itself while it is computed is unknown.
        self.signals.borrow_mut().insert(s, out.clone());
        for d in self.df.drivers_of(s) {
            let v = self.of(&d.value).resize(d.width);
            (0..d.width).for_each(|b| out.set(d.lsb + b, v.get(b)));
        }
        self.signals.borrow_mut().insert(s, out.clone());
        out
    }

    /// The value of a part of the dataflow.
    pub fn of(&self, n: &NodeRef) -> LogicVec {
        if let Some(v) = self.known.borrow().get(n) {
            return v.clone();
        }
        let v = self.evaluate(n);
        self.known.borrow_mut().insert(n.clone(), v.clone());
        v
    }

    /// Value of `n` with its operands extended as the documentation of
    /// `Node` says.
    fn evaluate(&self, n: &Node) -> LogicVec {
        let zero_extended = |n: &NodeRef, width: u32| self.of(n).resize(width);
        let at = |index: &NodeRef, signed: bool, stride: i64, bias: i64| {
            let index = self.of(index).with_signed(signed).to_i64();
            index.and_then(|i| i.checked_mul(stride)?.checked_add(bias))
        };
        let v = match n {
            Node::Const(v) => v.clone(),
            Node::Signal {
                signal: s,
                lsb,
                width,
                ..
            } => self.signal(*s).part_select(Some(i64::from(*lsb)), *width),
            Node::Slice {
                base, lsb, width, ..
            } => zero_extended(base, lsb + width).part_select(Some(i64::from(*lsb)), *width),
            Node::Dynamic {
                signal: s,
                index,
                signed,
                width,
                stride,
                bias,
                ..
            } => self
                .signal(*s)
                .part_select(at(index, *signed, *stride, *bias), *width),
            Node::Select {
                base,
                index,
                signed,
                width,
                stride,
                bias,
                ..
            } => self
                .of(base)
                .part_select(at(index, *signed, *stride, *bias), *width),
            Node::Mux {
                cond,
                then_value,
                else_value,
                ..
            } => match self.of(cond).to_bool() {
                Some(true) => zero_extended(then_value, width_of(n)),
                Some(false) => zero_extended(else_value, width_of(n)),
                None => LogicVec::conditional(
                    &LogicVec::xs(1),
                    &zero_extended(then_value, width_of(n)),
                    &zero_extended(else_value, width_of(n)),
                ),
            },
            Node::Op {
                op,
                args,
                width,
                signed,
                ..
            } => {
                let mut own: Vec<LogicVec> = args.iter().map(|a| self.of(a)).collect();
                if op == "**" {
                    own[1] = own[1].clone().with_signed(is_signed_exponent(&args[1]));
                }
                operator(op, &own, *width, *signed)
            }
            other => panic!("value {other:?}"),
        };
        assert_eq!(Some(v.width()), n.width(), "{n:?}");
        v.with_signed(false)
    }
}

fn width_of(n: &Node) -> u32 {
    let width = n.width();
    width.unwrap_or_else(|| panic!("no number of bits: {n:?}"))
}

fn is_signed_exponent(n: &Node) -> bool {
    match n {
        Node::Const(v) => v.is_signed(),
        Node::Op { op, .. } => op == "$signed",
        _ => false,
    }
}

fn operator(op: &str, own: &[LogicVec], width: u32, signed: bool) -> LogicVec {
    let widest = own.iter().map(LogicVec::width).max().unwrap_or(0);
    let wide = |i: usize, to: u32| own[i].clone().with_signed(signed).resize(to);
    let (x, y) = (|| wide(0, width), || wide(1, width));
    let (l, r) = (|| wide(0, widest), || wide(1, widest));
    match (op, own.len()) {
        ("{}", _) => LogicVec::concat(own).unwrap(),
        ("+", 2) => x().add(&y()),
        ("-", 2) => x().sub(&y()),
        ("*", 2) => x().mul(&y()),
        ("/", 2) => x().div(&y()),
        ("%", 2) => x().rem(&y()),
        ("&", 2) => x().and(&y()),
        ("|", 2) => x().or(&y()),
        ("^", 2) => x().xor(&y()),
        ("~^", 2) => x().xnor(&y()),
        ("<", 2) => l().lt(&r()),
        ("<=", 2) => l().le(&r()),
        (">=", 2) => l().ge(&r()),
        (">", 2) => l().gt(&r()),
        ("==", 2) => l().logic_eq(&r()),
        ("==?", 2) => l().wildcard_eq(&r()),
        ("!=", 2) => l().logic_ne(&r()),
        ("===", 2) => l().case_eq(&r()),
        ("!==", 2) => l().case_ne(&r()),
        ("!=?", 2) => l().wildcard_ne(&r()),
        ("**", 2) => x().pow(&own[1]),
        ("&&", 2) => own[0].logical_and(&own[1]),
        ("||", 2) => own[0].logical_or(&own[1]),
        ("$countones" | "$onehot" | "$onehot0", 1) => {
            let ones = own[0].to_binary_string().matches('1').count() as u64;
            let value = match op {
                "$countones" => ones,
                "$onehot" => u64::from(ones == 1),
                _ => u64::from(ones <= 1),
            };
            LogicVec::from_u64(width, value, false)
        }
        ("->", 2) => own[0].logical_not().logical_or(&own[1]),
        ("<->", 2) => {
            let [a, b] = [0, 1].map(|i| own[i].reduce_or());
            a.xnor(&b)
        }
        ("<<" | "<<<", 2) => x().shl(&own[1]),
        (">>", 2) => x().shr(&own[1]),
        (">>>", 2) => x().ashr(&own[1]),
        ("~", 1) => x().not(),
        ("-", 1) => x().neg(),
        ("+", 1) => x(),
        ("&", 1) => own[0].reduce_and(),
        ("|", 1) => own[0].reduce_or(),
        ("^", 1) => own[0].reduce_xor(),
        ("~|", 1) => own[0].reduce_nor(),
        ("~&", 1) => own[0].reduce_nand(),
        ("~^", 1) => own[0].reduce_xnor(),
        ("!", 1) => own[0].logical_not(),
        ("$signed" | "$unsigned", 1) => own[0].clone(),
        (op, 1) if op.starts_with('{') => {
            let count = op.trim_matches(['{', '}']).parse().unwrap();
            own[0].replicate(count).unwrap()
        }
        other => panic!("operator {other:?}"),
    }
}
