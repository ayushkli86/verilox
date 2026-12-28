// SPDX-License-Identifier: Apache-2.0
//! The dataflow and the elaborated Verilog of random procedures against the
//! constant evaluation of the same text, and what cones say about single bits
//! against changing them. `TESTING.md` says how to run other seeds.

#![allow(clippy::unwrap_used, clippy::panic)] // every function here is test code

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::Command;

use verilox_analysis::{Dataflow, DriverKind, Node, NodeRef, SignalBits};
use verilox_const::{Bit, LogicVec};
use verilox_elab::{Instance, InstanceId, ParamValue, SignalId, Value};
use verilox_testkit::evaluate::{number, signal, Built, Random, Values};

/// What a batch of modules may or may not use.
#[derive(Clone, Copy)]
enum Feature {
    /// Ranges that do not end at 0, and widths of one bit and around words.
    Ranges,
    /// Two packed dimensions.
    Dimensions,
    /// Indexes with any value, also negative.
    Indexes,
    Power,
    Inside,
    Streams,
    Unsized,
    Calls,
    Compound,
}

const FEATURES: u32 = 9;

/// A packed type.
#[derive(Clone)]
struct Type {
    signed: bool,
    dims: Vec<(i32, i32)>,
}

impl Type {
    fn plain(signed: bool, width: u32) -> Type {
        let dims = vec![(width as i32 - 1, 0)];
        Type { signed, dims }
    }

    fn text(&self) -> String {
        let sign = if self.signed { "signed " } else { "" };
        let dims = self.dims.iter().map(|(l, r)| format!("[{l}:{r}]"));
        format!("logic {sign}{}", dims.collect::<String>())
    }

    /// Number of elements of the first dimension.
    fn size(&self) -> u32 {
        self.dims[0].0.abs_diff(self.dims[0].1) + 1
    }

    fn low(&self) -> i32 {
        self.dims[0].0.min(self.dims[0].1)
    }

    fn width(&self) -> u32 {
        let sizes = self.dims.iter().map(|(l, r)| l.abs_diff(*r) + 1);
        sizes.product()
    }
}

/// What is done with a part of a signal.
#[derive(Clone, Copy, PartialEq)]
enum Access {
    Read,
    Write,
    Both,
}

/// Writes the text of modules with inputs `a`, `b` and `c`, a variable `t`
/// and an output `y`.
struct Writer<'r> {
    r: &'r mut Random,
    features: u32,
    types: [Type; 5],
    /// Texts that stand for a stream, and the stream.
    streams: Vec<(String, String)>,
}

const ALL: [&str; 4] = ["a", "b", "c", "t"];

impl<'r> Writer<'r> {
    /// A writer of plain text over a few bits of one dimension.
    fn small(r: &'r mut Random) -> Writer<'r> {
        let types = [(); 5].map(|()| {
            let (high, low) = (2 + r.below(5) as i32, [0, 0, -1, -2][r.below(4) as usize]);
            Type {
                signed: r.below(2) == 0,
                dims: vec![(high, low)],
            }
        });
        Writer {
            r,
            features: 0,
            types,
            streams: Vec::new(),
        }
    }

    fn on(&self, f: Feature) -> bool {
        self.features >> f as u32 & 1 == 1
    }

    fn random_type(&mut self) -> Type {
        let signed = self.r.below(2) == 0;
        let range = |r: &mut Random, size: i32, low: i32| match r.below(2) {
            0 => (low + size - 1, low),
            _ => (low, low + size - 1),
        };
        let r = &mut self.r;
        if self.features >> Feature::Dimensions as u32 & 1 == 1 && r.below(3) == 0 {
            let (outer, inner) = (2 + r.below(3) as i32, 1 + r.below(4) as i32);
            let low = [0, 0, 1, -2][r.below(4) as usize];
            let dims = vec![range(r, outer, low), range(r, inner, 0)];
            return Type { signed, dims };
        }
        if self.features >> Feature::Ranges as u32 & 1 == 0 || r.below(3) == 0 {
            return Type::plain(signed, 3 + r.below(5));
        }
        let sizes = [1, 2, 4, 5, 6, 8, 9, 31, 32, 33, 64, 65, 70];
        let size = sizes[r.below(sizes.len() as u32) as usize];
        let low = [0, 1, 4, -1, -3, -40][r.below(6) as usize];
        let dims = vec![range(r, size, low)];
        Type { signed, dims }
    }

    fn type_of(&self, name: &str) -> &Type {
        let at = "abcty".find(name).unwrap();
        &self.types[at]
    }

    /// A bit of the element of `name` that `step` counts from the lowest.
    fn at(&mut self, name: &str, step: &str) -> String {
        let ty = self.type_of(name).clone();
        let inner = ty.dims.get(1).map(|&(l, r)| {
            let nth = self.r.below(l.abs_diff(r) + 1) as i32;
            format!("[{}]", l.min(r) + nth)
        });
        let index = match (step.parse::<i32>(), ty.low()) {
            (Ok(step), low) => (low + step).to_string(),
            (Err(_), 0) => step.to_string(),
            (Err(_), low) => format!("{step} + {low}"),
        };
        format!("{name}[{index}]{}", inner.unwrap_or_default())
    }

    fn bit(&mut self, names: &[&str]) -> String {
        let name = self.r.pick(names);
        let nth = self.r.below(self.type_of(name).size());
        self.at(name, &nth.to_string())
    }

    /// An index into `name`, of an element it has unless the feature is on.
    fn index(&mut self, name: &str, access: Access) -> String {
        let (size, low) = (self.type_of(name).size(), self.type_of(name).low());
        // A write to one of more elements is not followed.
        if access != Access::Read && size > 60 {
            return (low + self.r.below(size) as i32).to_string();
        }
        if self.on(Feature::Indexes) && self.r.below(3) == 0 {
            let any = ["a", "b", "c", "{a}", "$signed(3'(a))", "$unsigned(3'(a))"];
            return self.r.pick(&any).into();
        }
        let bits = match size {
            1 => "1'b0".into(),
            2 | 3 => self.bit(&ALL[..3]),
            _ => format!("{}, {}", self.bit(&ALL[..3]), self.bit(&ALL[..3])),
        };
        match low {
            0 => format!("{{{bits}}}"),
            1.. => format!("{{{bits}}} + {low}"),
            _ => format!("$signed({{1'b0, {bits}}}) - {}", -low),
        }
    }

    /// Up to three elements at a place that is known only at run time.
    fn part(&mut self, name: &str, access: Access) -> String {
        let count = 1 + self.r.below(self.type_of(name).size().min(3));
        let index = self.index(name, access);
        format!("{name}[{index} {} {count}]", self.r.pick(&["+:", "-:"]))
    }

    fn select(&mut self, names: &[&str], access: Access) -> String {
        let name = self.r.pick(names);
        let ty = self.type_of(name).clone();
        match self.r.below(6) {
            0 => self.bit(&[name]),
            1 => {
                let index = self.index(name, access);
                format!("{name}[{index}]")
            }
            2 => self.part(name, access),
            _ => {
                let (i, j) = (self.r.below(ty.size()), self.r.below(ty.size()));
                let (low, high) = (ty.low() + i.min(j) as i32, ty.low() + i.max(j) as i32);
                match ty.dims[0].0 >= ty.dims[0].1 {
                    true => format!("{name}[{high}:{low}]"),
                    false => format!("{name}[{low}:{high}]"),
                }
            }
        }
    }

    fn leaf(&mut self, names: &[&str]) -> String {
        let plain = ["2'd2", "4'sd5", "-3", "3'sb101", "1'b1", "'1"];
        let unsized_ = [
            "'h1f",
            "'sh1f",
            "'h80000000",
            "'shffffffff",
            "40'sha5a5a5a5a5",
            "'0",
        ];
        match self.r.below(5) {
            0 => self.select(names, Access::Read),
            1 if self.on(Feature::Unsized) && self.r.below(2) == 0 => self.r.pick(&unsized_).into(),
            1 => self.r.pick(&plain).into(),
            _ => self.r.pick(names).into(),
        }
    }

    /// Notes a stream and returns the text without one that has its value.
    fn stream(&mut self, plain: String, stream: String) -> String {
        self.streams.push((plain.clone(), stream));
        plain
    }

    fn expression(&mut self, depth: u32, names: &[&str]) -> String {
        if depth == 0 || self.r.below(6) == 0 {
            return self.leaf(names);
        }
        let [a, b, c] = [(); 3].map(|()| self.expression(depth - 1, names));
        let binary = [
            "+", "-", "*", "&", "|", "^", "~^", "<", "<=", ">", ">=", "==", "!=", "===", "!==",
            "&&", "||", "->", "<->", "/", "%",
        ];
        match self.r.below(18) {
            0 => {
                let bit = self.bit(names);
                let conds = [bit.as_str(), "(a > b)", "c", "1'b1", "1'b0"];
                format!("({} ? {b} : {c})", self.r.pick(&conds))
            }
            1 => {
                let part = self.select(names, Access::Read);
                format!("{{{}, {part}, {}}}", self.r.pick(names), self.r.pick(names))
            }
            2 => format!("{{2{{{}}}}}", self.r.pick(names)),
            3 => {
                let unary = ["~", "-", "&", "|", "^", "!", "~|", "~&", "~^", "+"];
                format!("{}({a})", self.r.pick(&unary))
            }
            4 => {
                let by = [self.r.below(6).to_string(), "{b, 32'd1}".into()];
                let by = &by[usize::from(self.r.below(6) == 0)];
                format!("({a} {} {by})", self.r.pick(&["<<", ">>", "<<<", ">>>"]))
            }
            5 => format!("({a} {} c)", self.r.pick(&["<<", ">>", ">>>"])),
            6 => {
                let casts = [
                    "$signed",
                    "$unsigned",
                    "4'",
                    "7'",
                    "35'",
                    "signed'",
                    "a_t'",
                    "t_t'",
                ];
                format!("{}({a})", self.r.pick(&casts))
            }
            7 | 13 if self.on(Feature::Power) => {
                let by = [
                    self.r.below(5).to_string(),
                    self.bit(names),
                    "c".into(),
                    "3'sd5".into(),
                ];
                format!("({a} ** {})", by[self.r.below(4) as usize])
            }
            8 if self.on(Feature::Inside) => {
                let low = self.r.below(6);
                let high = low + self.r.below(6);
                let any = self.r.pick(&["4'b1??0", "3'b?1?", "b", "-2"]);
                format!("({a} inside {{{b}, [{low}:{high}], {any}}})")
            }
            9 if self.on(Feature::Inside) => {
                let op = self.r.pick(&["==?", "!=?"]);
                format!(
                    "({a} {op} {})",
                    self.r.pick(&["5'b1?x01", "3'b??1", "c", "4'sb1?00"])
                )
            }
            10 if self.on(Feature::Streams) => {
                let name = self.r.pick(names);
                let slices = 1 + self.r.below(9);
                match self.r.below(3) {
                    0 => self.stream(
                        format!("{name}_s'({name})"),
                        format!("{name}_s'({{>>{{{name}}}}})"),
                    ),
                    _ => self.stream(
                        format!("pack_{name}({slices}, {name})"),
                        format!("{name}_s'({{<<{slices}{{{name}}}}})"),
                    ),
                }
            }
            11 | 12 if self.on(Feature::Calls) => format!("pick({a}, {b})"),
            _ => format!("({a} {} {b})", self.r.pick(&binary)),
        }
    }

    fn body(&mut self) -> String {
        let e = self.expression(2, &ALL[..3]);
        let f = self.expression(3, &ALL);
        let bits = |w: &mut Self| {
            let bits = [(); 3].map(|()| w.bit(&ALL[..3]));
            (bits[0].clone(), bits[1].clone(), bits.join(", "))
        };
        let (one, two, three) = bits(self);
        match self.r.below(12) {
            0 => format!("t = {e}; y = {f};"),
            1 => format!("t = {e}; if ({one}) y = {f}; else y = {e};"),
            2 => {
                let part = self.select(&["y"], Access::Write);
                format!("t = {e}; y = {f}; if ({one}) {part} = {e}; else t = y;")
            }
            3 => {
                let (i, j) = (self.index("y", Access::Write), self.index("t", Access::Write));
                format!("t = {e}; y = {f}; y[{i}] = {e}; t[{j}] = {f}; y = y ^ t;")
            }
            4 => {
                let (to, part, from) = (
                    self.part("y", Access::Write),
                    self.select(&["y"], Access::Write),
                    self.part("t", Access::Read),
                );
                format!("t = {e}; y = {f}; {to} = {e}; {part} = {from};")
            }
            5 => {
                let (to, from) = (self.part("y", Access::Write), self.select(&["t"], Access::Read));
                format!("t = {e}; y = {e}; if ({one}) {to} = {from} + {f};")
            }
            6 => {
                let i = self.index("y", Access::Write);
                format!(
                    "t = {e}; casez ({{{three}}}) 3'b1?0: y = {f}; 3'b?01: begin y = {e}; y[{i}] = {f}; end default: y = t; endcase"
                )
            }
            7 if self.on(Feature::Compound) => {
                let i = self.index("t", Access::Both);
                let part = self.select(&["y"], Access::Both);
                let ops = ["+=", "-=", "*=", "&=", "|=", "^="];
                let (p, q) = (self.r.pick(&ops), self.r.pick(&ops));
                let s = self.r.pick(&["<<=", ">>=", ">>>="]);
                format!("t = {e}; y = {f}; y {p} t; t[{i}] {q} {e}; {part} {s} 3; y++; y = y ^ t;")
            }
            8 if self.on(Feature::Streams) => {
                let slices = 1 + self.r.below(9);
                let to = self.stream(
                    format!("y = unpack_y({slices}, "),
                    format!("{{<<{slices}{{y}}}} = ("),
                );
                format!("t = {e}; {to}y_s'({f})); if ({one}) {{t, y}} = {f}; y = y ^ t;")
            }
            _ => format!(
                "t = {e}; case ({{{one}, {two}}}) 0: y = {f}; 1, 2: y = t; default: begin y = {e}; y = y {} t; end endcase",
                self.r.pick(&["+", "^", "*"])
            ),
        }
    }

    /// Statements that can return `t` or `y` before the end of a function.
    fn returns(&mut self) -> String {
        let form = self.r.below(6);
        let names: &[&str] = match form {
            1 => &["b"],
            4 => &["a", "b", "c"],
            _ => &["t"],
        };
        let sizes = names.iter().map(|n| self.type_of(n).size());
        let count = sizes.min().unwrap().min(3);
        let step = format!("for (int i = 0; i < {count}; i++)");
        let [one, two, three] = [(); 3].map(|()| self.bit(&ALL[..3]));
        let [a, b, c, t] = ALL.map(|n| self.at(n, "i"));
        let y = self.at("y", "0");
        match form {
            0 => format!("if ({one}) return t;"),
            1 => format!("{step} begin if ({b}) return t; y = y ^ a; t = t + y; end"),
            2 => format!("case ({{{one}, {two}}}) 0: return y; 1: begin t = y; if ({three}) return t; end default: t = a; endcase"),
            3 => format!("if ({one}) begin if ({two}) return y; else t = c; end else begin y = t; if ({three}) return b; end"),
            4 => format!("{step} begin if ({a}) continue; if ({c}) break; if ({b}) return y; t = t ^ b; end"),
            _ => format!("{step} if ({t}) begin y = y + 1; if ({y}) return y; end"),
        }
    }

    fn case(&mut self, body: String) -> Case {
        let inputs = [0, 1, 2].map(|i| {
            let width = self.types[i].width();
            let digits = (0..width.div_ceil(4)).map(|_| format!("{:x}", self.r.below(16)));
            let digits: String = digits.collect();
            let top = width % 4;
            match top {
                0 => format!("{width}'h{digits}"),
                _ => format!("{width}'({}'h{digits})", width + 4 - top),
            }
        });
        Case {
            types: self.types.clone(),
            parts: [
                body,
                self.returns(),
                self.returns(),
                self.expression(2, &ALL[..3]),
            ],
            inputs,
            streams: std::mem::take(&mut self.streams),
        }
    }
}

/// Random loops in loops. A jump names the block that `disable` would leave
/// in its place: `break /*l1*/;` or `continue /*b1*/;`.
struct Nest<'r> {
    w: Writer<'r>,
    loops: u32,
}

impl Nest<'_> {
    /// An expression that has no x bits.
    fn value(&mut self, vars: &[String]) -> String {
        let vars = vars.iter().map(String::as_str);
        let names: Vec<&str> = ["a", "b", "c", "t", "y"].into_iter().chain(vars).collect();
        loop {
            let e = self.w.expression(2, &names[..5]);
            if !e.contains(['/', '%']) {
                return format!(
                    "({e} {} {})",
                    self.w.r.pick(&["+", "^"]),
                    self.w.r.pick(&names)
                );
            }
        }
    }

    fn condition(&mut self, vars: &[String]) -> String {
        let bits = self.w.r.pick(&["a", "b", "c", "t", "y"]);
        match (vars.last(), self.w.r.below(6)) {
            (Some(v), 0) => format!("{v} == {}", self.w.r.below(3)),
            (Some(v), 1..=3) => format!("{bits}[{v} & 1]"),
            (Some(v), 4) => format!("{bits} > {v}"),
            _ => format!("{bits}[{}]", self.w.r.below(3)),
        }
    }

    fn statement(&mut self, depth: u32, vars: &[String]) -> String {
        let (e, c) = (self.value(vars), self.condition(vars));
        match self.w.r.below(9) {
            0 | 1 if depth > 0 => self.nested(depth, vars),
            2 if depth > 0 => format!(
                "if ({c}) begin {} end else {}",
                self.statement(depth - 1, vars),
                self.statement(depth - 1, vars)
            ),
            3 | 4 if self.loops > 0 && !vars.is_empty() => {
                let own = &vars[vars.len() - 1][1..];
                let jump = match self.w.r.below(2) {
                    0 => format!("break /*l{own}*/;"),
                    _ => format!("continue /*b{own}*/;"),
                };
                format!("if ({c}) {jump}")
            }
            5 => format!("y[{}[1:0]] = {e};", self.w.r.pick(&["a", "b", "t"])),
            6 => format!("t = {e};"),
            _ => format!("y = {e};"),
        }
    }

    fn nested(&mut self, depth: u32, vars: &[String]) -> String {
        self.loops += 1;
        let k = self.loops;
        let (i, first) = (format!("i{k}"), 1 + self.w.r.below(2));
        let inner: Vec<String> = vars.iter().chain([&i]).cloned().collect();
        let mut run = String::new();
        for _ in 0..1 + self.w.r.below(3) {
            run += &self.statement(depth - 1, &inner);
        }
        let end = match self.w.r.below(4) {
            0 => format!("&& !{}[{i} & 1]", self.w.r.pick(&["a", "t", "y"])),
            1 => format!("&& {i} < {}[1:0]", self.w.r.pick(&["b", "c"])),
            _ => String::new(),
        };
        let start = match (vars.last(), self.w.r.below(5)) {
            (Some(outer), 0 | 1) => outer.as_str(),
            (_, 2) => self.w.r.pick(&["b[1:0]", "a[0]", "c[1:0]"]),
            (_, 3) => "1",
            _ => "0",
        };
        let head = match self.w.r.below(6) {
            0 => format!("repeat ({first}) begin : b{k} {i} = {i} + 1;"),
            1 => format!("while ({i} < {first} {end}) begin : b{k} {i} = {i} + 1;"),
            2 => format!("for (int {i} = 2; {i} >= 0; {i}--) begin : b{k}"),
            _ => format!("for (int {i} = {start}; {i} < 3 {end}; {i}++) begin : b{k}"),
        };
        format!("begin : l{k} int {i}; {i} = 0; {head} {run} end end ")
    }
}

/// `body` with each jump as the `disable` of the block it names.
fn with_disable(body: &str) -> String {
    let jump = |part: &str| {
        let ways = ["break /*", "continue /*"];
        let (before, name) = ways.iter().find_map(|w| part.rsplit_once(w))?;
        Some(format!("{before}disable {}", name.trim_end_matches("*/")))
    };
    let parts = body.split_inclusive("*/");
    parts.map(|p| jump(p).unwrap_or_else(|| p.into())).collect()
}

/// A procedure that sets `y`.
#[derive(Clone)]
struct Case {
    /// Types of `a`, `b`, `c`, `t` and `y`.
    types: [Type; 5],
    /// What the procedure does, what the function with returns does before and
    /// after the same, and what a port is connected to.
    parts: [String; 4],
    /// Values of the first three.
    inputs: [String; 3],
    /// Texts that stand for a stream, and the stream.
    streams: Vec<(String, String)>,
}

impl Case {
    fn plain_types(&self) -> [String; 5] {
        [0, 1, 2, 3, 4].map(|i| self.types[i].text())
    }

    /// The functions with what the procedure does, which end in `suffix`.
    fn functions(&self, suffix: &str) -> String {
        let [a, b, c, t, y] = self.plain_types();
        let [body, early, late, port] = &self.parts;
        format!(
            "function automatic {y} f{suffix}(input {a} a, input {b} b, input {c} c);
               {t} t; {y} y;
               begin {body} return y; end
             endfunction
             function automatic {y} g{suffix}(input {a} a, input {b} b, input {c} c);
               {t} t; {y} y;
               t = f{suffix}(b, a, c); y = b;
               {early}
               {body}
               {late}
               return f{suffix}(c, t, y);
             endfunction
             function automatic {a} h{suffix}(input {a} a, input {b} b, input {c} c);
               {t} t; {y} y;
               t = {port}; y = t; return y;
             endfunction\n"
        )
    }

    /// The constants that the outputs of the module have for the inputs.
    fn constants(&self) -> String {
        let [a, b, c, _, y] = self.plain_types();
        let [p, q, r] = &self.inputs;
        let mut out = String::new();
        for (name, ty) in ["a", "b", "c", "t", "y"].iter().zip(&self.types) {
            let (text, width) = (ty.text(), ty.width());
            let _ = writeln!(
                out,
                "typedef {text} {name}_t; typedef logic [{width}-1:0] {name}_s;"
            );
            // LRM 11.4.14.2: slices are counted from the right, so that the
            // leftmost one can be shorter.
            for (way, to, from) in [("pack", "at", "i"), ("unpack", "i", "at")] {
                let call = format!("{way}_{name}(");
                if self.streams.iter().any(|(s, _)| s.contains(&call)) {
                    let _ = writeln!(
                        out,
                        "function automatic {name}_s {way}_{name}(int n, {name}_s v);
                           for (int i = 0; i < {width}; i++) begin
                             int low, at;
                             low = {width} - (i / n + 1) * n;
                             at = (low < 0 ? 0 : low) + i % n;
                             {way}_{name}[{to}] = v[{from}];
                           end
                         endfunction"
                    );
                }
            }
        }
        let _ = write!(
            out,
            "function automatic logic [4:0] pick(input logic signed [2:0] i, input logic [4:0] v);
               return v[i[1:0]] ? {{v[1:0], i}} : v + i;
             endfunction
             {}
             localparam {a} A = {p}; localparam {b} B = {q}; localparam {c} C = {r};
             localparam {y} Y = f(A, B, C); localparam {y} W = g(A, B, C);
             localparam {a} V = h(A, B, C);\n",
            self.functions("")
        );
        out
    }

    fn module(&self, name: &str) -> String {
        let [a, b, c, t, y] = self.plain_types();
        let [body, _, _, port] = &self.parts;
        let jumping = with_disable(body);
        let suffix = if self.streams.is_empty() { "" } else { "_s" };
        let functions = match self.streams.is_empty() {
            true => String::new(),
            false => self.functions(suffix),
        };
        let mut text = format!(
            "{functions}
               assign z = f{suffix}(a, b, c);
               always_comb w = g{suffix}(a, b, c);
               {t} t;
               always_comb begin {jumping} end
               {name}_port port (.i({port}), .o(v));
             endmodule\n"
        );
        for (plain, stream) in &self.streams {
            text = text.replace(plain, stream);
        }
        format!(
            "module {name}_port (input {t} i, output {y} o); assign o = i; endmodule
             module {name} (input {a} a, input {b} b, input {c} c, output {y} y, z, w, output {a} v);
             {}{text}",
            self.constants()
        )
    }
}

/// The outputs of a module and the constants they are compared with. The
/// third says whether a condition in it can be unknown.
const OUTPUTS: [(&str, &str, bool); 4] = [
    ("y", "Y", false),
    ("z", "Y", false),
    ("w", "W", true),
    ("v", "V", false),
];

fn constant(inst: &Instance, name: &str) -> LogicVec {
    let p = inst.params.iter().find(|p| p.name == name).unwrap();
    match &p.value {
        ParamValue::Value(Value::Logic(v), _) => v.clone().with_signed(false),
        other => panic!("{other:?}"),
    }
}

/// What a comparison found: the number of the module and what is wrong.
type Failure = (usize, String);

/// A way to compare modules with their constants.
type Check = dyn Fn(&mut Random, &[Case]) -> Result<Counts, Failure>;

/// Counts of a comparison.
#[derive(Default)]
struct Counts {
    /// Changes of one input bit that change an output bit.
    flips: usize,
    outputs: usize,
    /// Outputs with a bit that only one side knows.
    unknown: usize,
}

fn is_01(b: Bit) -> bool {
    matches!(b, Bit::Zero | Bit::One)
}

/// Whether the bits that both know are the same.
fn agree(a: &LogicVec, b: &LogicVec) -> bool {
    let differ = |i: u32| is_01(a.get(i)) && is_01(b.get(i)) && a.get(i) != b.get(i);
    a.width() == b.width() && !(0..a.width()).any(differ)
}

/// Whether anything that the value is computed from has unknown bits.
fn has_x(df: &Dataflow, values: &Values, n: &NodeRef) -> bool {
    let through = n.signals().into_iter().flat_map(|s| df.drivers_of(s));
    !values.of(n).is_known()
        || n.operands().any(|a| has_x(df, values, a))
        || through.map(|d| &d.value).any(|v| has_x(df, values, v))
}

/// Whether an output is computed from an x that no source writes, such as a
/// bit outside a signal, in a comparison that takes it as a value or as a
/// wildcard, or with `any` at all. Hardware has no such value.
fn reads_x(built: &Built, top: InstanceId, outputs: &[&str], any: bool) -> bool {
    let (df, inst) = (&built.df, &built.design[top]);
    let id = SignalId::new(top, 0);
    let pairs = [("a", "A"), ("b", "B"), ("c", "C")];
    let inputs = pairs.map(|(s, p)| (signal(inst, id, s), constant(inst, p)));
    let values = Values::new(df, &inputs);
    let mut seen = std::collections::HashSet::new();
    let drivers = outputs.iter().map(|o| signal(inst, id, o));
    let mut open: Vec<&NodeRef> = Vec::new();
    open.extend(drivers.flat_map(|s| df.drivers_of(s)).map(|d| &d.value));
    // A value with an unknown node in it has no bits to look at.
    let is_known = |n: &NodeRef| {
        let known = AssertUnwindSafe(|| values.of(n).is_known());
        catch_unwind(known).unwrap_or(false)
    };
    let is_x = |n: &&NodeRef| !matches!(***n, Node::Const(_)) && !is_known(n);
    while let Some(n) = open.pop() {
        if !seen.insert(std::ptr::from_ref::<Node>(n)) {
            continue;
        }
        let compared = match &**n {
            Node::Op { op, args, .. } => match op.as_ref() {
                "==?" | "!=?" => &args[1..],
                "===" | "!==" => &args[..],
                _ => &[],
            },
            _ => &[],
        };
        if any && is_x(&n) || compared.iter().any(|r| is_x(&r)) {
            return true;
        }
        open.extend(n.operands());
        let read = n.signals().into_iter().flat_map(|s| df.drivers_of(s));
        open.extend(read.map(|d| &d.value));
    }
    false
}

fn output_of(df: &Dataflow, inputs: &[(SignalId, LogicVec)], y: SignalId, width: u32) -> LogicVec {
    match df.drivers_of(y).next() {
        Some(_) => Values::new(df, inputs).signal(y),
        None => LogicVec::xs(width),
    }
}

/// Compares the dataflow of each procedure, also as a function that is called
/// and with returns in it, with what a constant function with the same text
/// returns, also with inputs that are held.
fn compare(r: &mut Random, cases: &[Case]) -> Result<Counts, Failure> {
    let modules = cases.iter().enumerate();
    let text = modules.map(|(i, c)| c.module(&format!("m{i}")));
    let built = Built::new(text.collect()).map_err(|e| (0, e))?;
    let elaborated = built.elaborated().and_then(Built::new);
    let elaborated = elaborated.map_err(|e| (0, format!("elaborated Verilog: {e}")))?;
    let (design, df) = (&built.design, &built.df);
    let unfollowed = df
        .diagnostics
        .iter()
        .find(|d| matches!(d.code.as_str(), "W-UNFOLLOWED" | "W-LOOP-UNROLL"));
    if let Some(d) = unfollowed {
        return Err((0, format!("{d:?}")));
    }
    let number = |inst: &Instance| inst.definition[1..].parse::<usize>().unwrap();
    let mut given: Vec<(SignalBits, LogicVec)> = Vec::new();
    let mut values = Vec::new();
    for &top in &design.tops {
        let inst = &design[top];
        let id = SignalId::new(top, 0);
        let pairs = [("a", "A"), ("b", "B"), ("c", "C")];
        let inputs = pairs.map(|(s, p)| (signal(inst, id, s), constant(inst, p)));
        for (s, v) in &inputs {
            for bit in 0..v.width() {
                let value = v.part_select(Some(i64::from(bit)), 1);
                given.push((SignalBits::new(*s, bit, 1), value));
            }
        }
        values.push((top, inputs));
    }
    let all_held = df.with_constants(&given);
    given.retain(|_| r.below(3) > 0);
    let some_held = df.with_constants(&given);
    let mut counts = Counts::default();
    for (top, mut inputs) in values {
        let inst = &design[top];
        let id = SignalId::new(top, 0);
        let fail = |what: String| Err((number(inst), what));
        let again = elaborated.design.tops.iter();
        let again = again
            .copied()
            .find(|t| elaborated.design[*t].definition == inst.definition);
        let Some(again) = again else {
            return fail("not in the elaborated Verilog".into());
        };
        let same = |s: &SignalId| {
            let name = &design[s.instance()].signals[s.index()].name;
            signal(&elaborated.design[again], SignalId::new(again, 0), name)
        };
        let twins: Vec<(SignalId, LogicVec)> =
            inputs.iter().map(|(s, v)| (same(s), v.clone())).collect();
        for (output, value, branches) in OUTPUTS {
            let y = signal(inst, id, output);
            let expected = constant(inst, value);
            let width = expected.width();
            let found = output_of(df, &inputs, y, width);
            counts.outputs += 1;
            let text = |v: &LogicVec| v.to_binary_string();
            // An `if` takes an unknown condition as false, which a value does
            // not say.
            if text(&found) != text(&expected) {
                if !branches || !agree(&found, &expected) {
                    let (found, expected) = (text(&found), text(&expected));
                    return fail(format!("{output} is {found}, not {expected}"));
                }
                counts.unknown += 1;
            }
            let again = output_of(&elaborated.df, &twins, same(&y), width);
            if text(&again) != text(&found) {
                let (again, found) = (text(&again), text(&found));
                return fail(format!(
                    "{output} is {again} in elaborated Verilog, not {found}"
                ));
            }
            for d in all_held.drivers_of(y) {
                let bits = expected.part_select(Some(i64::from(d.lsb)), d.width);
                let values = Values::new(&all_held, &[]);
                let folded = matches!(*d.value, Node::Const(_));
                if bits.is_known() && !folded && !has_x(&all_held, &values, &d.value) {
                    return fail(format!("{output} is {:?} with all inputs held", d.value));
                }
                let value = values.of(&d.value).resize(d.width);
                let lost = !branches && value.is_known() && value != bits;
                if lost || !agree(&value, &bits) {
                    let bits = text(&bits);
                    return fail(format!(
                        "{output} is {:?} with all inputs held, not {bits}",
                        d.value
                    ));
                }
            }
            let held = output_of(&some_held, &inputs, y, width);
            if text(&held) != text(&found) {
                let (held, found) = (text(&held), text(&found));
                return fail(format!(
                    "{output} is {held} with some bits held, not {found}"
                ));
            }
            let mut cones: HashMap<u32, Vec<SignalBits>> = HashMap::new();
            for i in 0..inputs.len() {
                let width_in = inputs[i].1.width();
                let start = r.below(width_in);
                for bit in (0..width_in.min(4)).map(|b| (start + b) % width_in) {
                    let old = inputs[i].1.get(bit);
                    let new = if old == Bit::One { Bit::Zero } else { Bit::One };
                    inputs[i].1.set(bit, new);
                    let changed = output_of(df, &inputs, y, width);
                    inputs[i].1.set(bit, old);
                    // Arithmetic is all x with an x anywhere, also in bits
                    // that a result does not depend on.
                    let differ = |b: &u32| {
                        let (old, new) = (found.get(*b), changed.get(*b));
                        is_01(old) && is_01(new) && old != new
                    };
                    for b in (0..width).filter(differ) {
                        let cone = cones.entry(b).or_insert_with(|| {
                            let bit = SignalBits::new(y, b, 1);
                            df.fan_in_bits(bit, &BTreeSet::new()).bits
                        });
                        let has = cone.iter().any(|c| {
                            c.signal == inputs[i].0 && (c.lsb..c.lsb + c.width).contains(&bit)
                        });
                        if !has {
                            let input = ALL[i];
                            return fail(format!(
                                "bit {bit} of {input} changes bit {b} of {output}, which its cone does not have"
                            ));
                        }
                        counts.flips += 1;
                    }
                }
            }
        }
    }
    Ok(counts)
}

/// Texts with less in them: without a statement, or with an operand in place
/// of something in parentheses or braces.
fn smaller(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut start = 0;
    for (i, c) in bytes.iter().enumerate() {
        match c {
            b';' if open.is_empty() => {
                out.push(format!("{}{}", &text[..start], &text[i + 1..]));
                start = i + 1;
            }
            b'(' | b'{' => open.push(i),
            b')' | b'}' => {
                let Some(from) = open.pop() else { continue };
                let name = bytes[..from]
                    .iter()
                    .rposition(|c| !(c.is_ascii_alphanumeric() || b"_'$".contains(c)));
                let name = name.map_or(0, |n| n + 1);
                let inner = &text[from + 1..i];
                let mut parts = vec!["a", "b", "1'b1", inner];
                parts.extend(inner.split_once(' ').map(|(first, _)| first));
                parts.extend(inner.rsplit_once(' ').map(|(_, last)| last));
                for part in parts.iter().filter(|p| p.len() < i - name) {
                    out.push(format!("{}{part}{}", &text[..name], &text[i + 1..]));
                }
            }
            _ => {}
        }
    }
    out.sort_by_key(String::len);
    out
}

/// A check with a panic as a failure of the first case.
fn caught(check: &Check, r: &mut Random, cases: &[Case]) -> Result<Counts, Failure> {
    let run = AssertUnwindSafe(|| check(r, cases));
    catch_unwind(run).unwrap_or_else(|e| {
        let text = e.downcast_ref::<String>().cloned();
        let text = text.or(e.downcast_ref::<&str>().map(ToString::to_string));
        Err((0, text.unwrap_or_default()))
    })
}

/// The smallest text found that is still wrong in the same way, and how.
fn reduced(check: &Check, case: &Case, seed: u32) -> String {
    let wrong = |case: &Case| {
        let legal = Built::new(case.module("m0")).is_ok();
        let found = legal.then(|| caught(check, &mut Random(seed), std::slice::from_ref(case)));
        found.and_then(Result::err).map(|(_, what)| what)
    };
    let kind = |what: &str| {
        let letters = what.chars().filter(|c| c.is_alphabetic() && *c != 'x');
        letters.take(20).collect::<String>()
    };
    let mut best = (case.clone(), wrong(case));
    let mut tries = 0;
    let mut again = best.1.is_some();
    while again && tries < 3000 {
        again = false;
        for part in 0..case.parts.len() {
            for text in smaller(&best.0.parts[part]) {
                let mut less = best.0.clone();
                less.parts[part] = text;
                tries += 1;
                let what = wrong(&less);
                if what.as_deref().map(kind) == best.1.as_deref().map(kind) {
                    best = (less, what);
                    again = true;
                    break;
                }
            }
        }
    }
    let (case, what) = best;
    format!("{}\n{}", what.unwrap_or_default(), case.module("m0"))
}

fn checked(check: &Check, r: &mut Random, cases: &[Case], seed: u32) -> Counts {
    let what = match caught(check, r, cases) {
        Ok(counts) => return counts,
        Err((_, what)) => what,
    };
    for case in cases {
        let text = case.module("m0");
        if let Err(e) = Built::new(text.clone()) {
            panic!("seed {seed}: {e}\n{text}");
        }
        if caught(check, &mut Random(seed), std::slice::from_ref(case)).is_err() {
            panic!("seed {seed}: {what}\n{}", reduced(check, case, seed));
        }
    }
    panic!("seed {seed}, only with the other modules: {what}");
}

fn random_cases(r: &mut Random, count: u32) -> Vec<Case> {
    let mut features = 0;
    for f in 0..FEATURES {
        features |= u32::from(r.below(3) > 0) << f;
    }
    let case = |_| {
        let types = [(); 5].map(|()| Type::plain(false, 1));
        let mut w = Writer {
            r: &mut *r,
            features,
            types,
            streams: Vec::new(),
        };
        w.types = [(); 5].map(|()| w.random_type());
        let body = w.body();
        w.case(body)
    };
    (0..count).map(case).collect()
}

/// Modules that use the same features, those that a seed chooses.
const BATCH: u32 = 20;

fn check_random(check: &Check) -> Counts {
    let seed = number("VERILOX_SEED", 5);
    let mut total = Counts::default();
    for batch in 0..number("VERILOX_CASES", 200).div_ceil(BATCH) {
        let seed = seed.wrapping_add(batch);
        let mut r = Random(seed);
        let cases = random_cases(&mut r, BATCH);
        let counts = checked(check, &mut r, &cases, seed);
        total.flips += counts.flips;
        total.outputs += counts.outputs;
        total.unknown += counts.unknown;
    }
    total
}

#[test]
fn dataflow_matches_constant_evaluation() {
    let total = check_random(&compare);
    assert!(total.flips > 3 * total.outputs, "{} changes", total.flips);
    assert!(
        total.unknown * 20 < total.outputs,
        "{} unknown",
        total.unknown
    );
}

#[test]
fn jumps_match_constant_evaluation() {
    let mut r = Random(3);
    let mut cases = Vec::new();
    for _ in 0..80 {
        let mut nest = Nest {
            w: Writer::small(&mut r),
            loops: 0,
        };
        let body = format!("t = a ^ b; y = c; {}", nest.nested(3, &[]));
        cases.push(nest.w.case(body));
    }
    let counts = checked(&compare, &mut r, &cases, 3);
    assert!(counts.flips > 200, "{} changes", counts.flips);
}

/// Loops whose value uses the one of the step before several times.
#[test]
fn loops_match_constant_evaluation() {
    let step = |body: &str| format!("for (int i = 0; i < 16; i++) begin {body} end");
    let bodies = [
        format!("y = a; {}", step("y = {y[22:0], 1'b0} ^ ((y[23] ^ b[i]) ? 24'h4c11db : 24'h0);")),
        format!("y = 0; t = 0; {}", step("if (b[i]) begin y[t[4:0]] = a[i]; t = t + 1; end")),
        format!("y = 0; t = 0; {}", step("if (b[i]) begin y[i] = a[t[4:0]]; t = t + 1; end")),
        format!("y = 0; t = 1; {}", step("if (t[0] && !a[23 - i]) y = y + 1; else t = 0;")),
        format!("t = b; y = a; {}", step("y = (y & t) ^ (y >> 1) ^ (t + y); t = t ^ (t >> 3);")),
        format!("t = 0; y = a; {}", step("if (y[0] == b[i] || y[2]) t = t + y; else if (t[1]) break; y = y ^ t ^ (y >> 1);")),
        format!("t = 0; y = a; {}", step("t[0] = (t[0] && b[i]) || (t[0] && a[i]) || c[i]; if (t[0] && y[0]) continue; y = {y[0], y[23:1]};")),
        "y = a; for (int i = 0; i < 5; i++) if (b[i]) y = (y >> (1 << i)) | (y << (24 - (1 << i)));".into(),
        format!("t = a; y = 0; {}", step("if (b[0]) break; t[7:3] = ^c; if (c[i]) t[9 +: 4] = &a; y = y ^ t;")),
        format!("t = a; y = 0; {}", step("if (b[i]) continue; t[7:3] = |c; y = {y[20:0], t[4:2]};")),
        format!("t = a; y = c; {}", step("if (b[i]) begin y = t + i; break; end t = t ^ i;")),
        format!("t = a; y = 0; {}", step("if (!b[i]) begin y = i; break; end if (a[i] && c[i]) begin y = t; break; end t = t + c;")),
        "t = a; begin int i; for (i = 0; i < 24; i++) begin if (b[i]) break; if (!c[i]) t = t ^ i; end y = t + i; end".into(),
    ];
    let mut r = Random(11);
    let cases = bodies.map(|body| {
        let mut w = Writer {
            r: &mut r,
            features: 0,
            types: [(); 5].map(|()| Type::plain(false, 24)),
            streams: Vec::new(),
        };
        w.case(body)
    });
    let counts = checked(&compare, &mut r, &cases, 11);
    assert!(counts.flips > 500, "{} changes", counts.flips);
}

/// An expression on whole names, for those that have no [`Type`].
fn simple(r: &mut Random, depth: u32, names: &[&str]) -> String {
    if depth == 0 || r.below(6) == 0 {
        return match r.below(5) {
            0 => format!("{}[{}:1]", r.pick(names), 1 + r.below(2)),
            1 => r
                .pick(&["2'd2", "4'sd5", "-3", "3'sb101", "1'b1", "'1"])
                .into(),
            _ => r.pick(names).into(),
        };
    }
    let mut sub = || simple(r, depth - 1, names);
    let (a, b, c) = (sub(), sub(), sub());
    let binary = [
        "+", "-", "*", "&", "|", "^", "~^", "<", ">=", "==", "!=", "&&", "||", "->", "<->", "/",
        "%",
    ];
    match r.below(14) {
        0 => format!("({} ? {b} : {c})", r.pick(&["a[0]", "(a > b)", "c"])),
        1 => format!(
            "{{{}, {}[1:0], {}}}",
            r.pick(names),
            r.pick(names),
            r.pick(names)
        ),
        2 => format!("{{2{{{}}}}}", r.pick(names)),
        3 => format!("{}({a})", r.pick(&["~", "-", "&", "|", "^", "!", "~|"])),
        4 => format!("({a} {} {})", r.pick(&["<<", ">>", ">>>"]), r.below(6)),
        5 => format!("({a} {} c)", r.pick(&["<<", ">>", ">>>"])),
        6 => format!("{}({a})", r.pick(&["$signed", "$unsigned", "4'", "7'"])),
        7 => format!("({a} ** {})", r.pick(&["0", "3", "a[1:0]", "c[2:0]"])),
        8 => format!(
            "{}({})",
            r.pick(&["$countones", "$onehot", "$onehot0"]),
            r.pick(names)
        ),
        _ => format!("({a} {} {b})", r.pick(&binary)),
    }
}

/// Statements on variables that `BLOCK` declares, down to `depth` levels:
/// loops, jumps, parts of arrays and structures, compound assignments and
/// changes inside expressions.
fn statement(r: &mut Random, depth: u32) -> String {
    let names = [
        "a", "b", "c", "t", "y", "s", "u", "p.hi", "p.lo", "m[1]", "m[k]", "w[2]",
    ];
    let places = [
        "t",
        "y",
        "s",
        "u",
        "p",
        "p.hi",
        "p.lo",
        "m[2]",
        "m[k]",
        "w[1]",
        "w[k][2:1]",
        "y[1:0]",
        "y[k]",
        "n",
    ];
    let target = r.pick(&places);
    // A division by zero gives x, which only 2-state variables turn into 0.
    let known = |e: String| e.replace(" / ", " + ").replace(" % ", " - ");
    let (e, f) = (known(simple(r, 1, &names)), known(simple(r, 2, &names)));
    if depth > 0 && r.below(2) == 0 {
        let (x, y) = (statement(r, depth - 1), statement(r, depth - 1));
        return match r.below(8) {
            0 => format!("if ({e}) begin {x} end else begin {y} end"),
            1 => format!(
                "for (int i = 0; i < 3; i++) begin k = 2'(i); {x} if (a[i]) continue; {y} end"
            ),
            2 => format!("begin : b{depth} {x} if (b[0]) disable b{depth}; {y} end"),
            3 => format!("case (k) 0: begin {x} end 1, 3: begin {y} end default: ; endcase"),
            4 => format!(
                "case (p.hi) inside [1:4], 9: begin {x} end m: begin {y} end default: u++; endcase"
            ),
            5 => format!("foreach (m[i]) begin m[i] ^= 4'(i + t); if (u[i]) begin {x} end end"),
            6 => format!("begin int v = 3; while (v > 0) begin v--; {x} if (y[1]) break; end end"),
            _ => format!("begin automatic logic signed [3:0] t = -3; t = {f}; {x} s += t; end {y}"),
        };
    }
    let op = r.pick(&["+", "-", "*", "&", "|", "^", "<<", ">>", ">>>"]);
    match r.below(12) {
        0 => format!("{target}++;"),
        1 => "s = u-- + ++k;".into(),
        2 => format!("{{y, u[2:0]}} = {f};"),
        3 => format!("{{p.lo, m[3]}} {}= {e};", r.pick(&["+", "^", "<<"])),
        4 => format!("m[{}] = '{{{e}, t}};", r.pick(&["0:1", "1:2", "2:3"])),
        5 => "w = '{default: u, 1: s}; m[0:1] = m[2:3];".into(),
        6 => format!("p = '{{hi: {e}, lo: b}}; {{<<{{u}}}} = 8'({f});"),
        7 => format!("n = {{<<2{{p.hi, s, k}}}}; {target} -= n;"),
        8 => format!("{target} = (s = {e}) + 1;"),
        9 => format!("{target} = {f};"),
        _ => format!("{target} {op}= {e};"),
    }
}

/// Declares what [`statement`] uses and gives all of it a value.
const BLOCK: &str = "begin
    byte s; bit [7:0] u; logic [1:0] k; logic [3:0] m [4]; logic [0:4] w [1:3]; int n;
    struct packed {logic signed [3:0] hi; bit [2:0] lo;} p;
    t = a; y = b; s = c; u = a; k = b; n = c; p = {a, b}; m = '{a, b, c, 5}; w = '{default: 9};";

#[test]
fn statements_match_constant_evaluation() {
    let mut r = Random(23);
    let mut cases = Vec::new();
    for _ in 0..80 {
        let types = [(); 5].map(|()| Type::plain(r.below(2) == 0, 3 + r.below(5)));
        let body = [(); 3].map(|()| statement(&mut r, 2)).join(" ");
        let body = format!("{BLOCK} {body} y = y ^ s ^ u ^ k ^ n ^ p ^ m[k] ^ w[2]; end");
        let mut w = Writer {
            r: &mut r,
            features: 0,
            types,
            streams: Vec::new(),
        };
        cases.push(w.case(body));
    }
    let counts = checked(&compare, &mut r, &cases, 23);
    assert!(counts.flips > 2000, "{} changes", counts.flips);
}

/// A module that tells whether the outputs of `case` are its constants: `w`,
/// whose conditions can be unknown, in bit 1, and the others in bit 0.
fn wrapper(i: usize, case: &Case, inst: &Instance) -> String {
    let [p, q, r] = &case.inputs;
    let mut out = format!("module w{i} (output [1:0] ok);\n");
    let mut tests = [Vec::new(), Vec::new()];
    for (output, value, branches) in OUTPUTS {
        let expected = constant(inst, value);
        let width = expected.width();
        let digits = |digit: fn(Bit) -> char| -> String {
            (0..width).rev().map(|b| digit(expected.get(b))).collect()
        };
        let known = digits(|b| if is_01(b) { '1' } else { '0' });
        let ones = digits(|b| if b == Bit::One { '1' } else { '0' });
        let _ = writeln!(out, "wire [{width}-1:0] {output};");
        tests[usize::from(branches)].push(format!(
            "(({output} ^ {width}'b{ones}) & {width}'b{known}) == 0"
        ));
    }
    let [others, w] = tests.map(|t| t.join(" && "));
    let _ = writeln!(
        out,
        "m{i} u (.a({p}), .b({q}), .c({r}), .y, .z, .w, .v); assign ok[0] = {others}; assign ok[1] = {w}; endmodule"
    );
    out
}

/// Compares what Yosys computes from the RTLIL of each module with what
/// constant functions return.
fn compare_rtlil(_: &mut Random, cases: &[Case]) -> Result<Counts, Failure> {
    let modules = cases.iter().enumerate();
    let text: String = modules.map(|(i, c)| c.module(&format!("m{i}"))).collect();
    let built = Built::new(text.clone()).map_err(|e| (0, e))?;
    let count = cases.len();
    let mut all = format!("module all (output [2*{count}-1:0] ok);\n");
    let mut wrappers = String::new();
    for &top in &built.design.tops {
        let inst = &built.design[top];
        let i: usize = inst.definition[1..].parse().unwrap();
        wrappers += &wrapper(i, &cases[i], inst);
        let _ = writeln!(all, "w{i} w{i} (.ok(ok[{i}*2+:2]));");
    }
    let text = format!("{text}{wrappers}{all}endmodule\n");
    let rtlil = Built::new(text)
        .and_then(|b| b.rtlil())
        .map_err(|e| (0, e))?;
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("random-{}.il", std::process::id()));
    std::fs::write(&file, rtlil).unwrap();
    let script = format!(
        "read_rtlil {}; hierarchy -top all; proc; flatten; opt_clean; setundef -undriven -undef; eval -show ok all",
        file.display()
    );
    let run = Command::new(std::env::var_os("VERILOX_YOSYS").unwrap())
        .args(["-Q", "-T", "-p", &script])
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&run.stdout);
    let result = log
        .lines()
        .find_map(|l| l.strip_prefix("Eval result: \\ok = "));
    let Some(bits) = result.and_then(|r| r.trim_end_matches('.').split('\'').nth(1)) else {
        return Err((0, format!("no result from yosys: {log}")));
    };
    let mut counts = Counts::default();
    for (i, bit) in bits.chars().rev().enumerate() {
        match bit {
            '1' => counts.outputs += 1,
            '0' => {
                let (i, branches) = (i / 2, i % 2 == 1);
                let named = |t: &&InstanceId| built.design[**t].definition == format!("m{i}");
                let top = built.design.tops.iter().find(named).unwrap();
                let outputs = OUTPUTS.iter().filter(|o| o.2 == branches);
                let outputs: Vec<&str> = outputs.map(|o| o.0).collect();
                if !reads_x(&built, *top, &outputs, branches) {
                    return Err((i, "an output is wrong in RTLIL".into()));
                }
                counts.unknown += 1;
            }
            _ => counts.unknown += 1,
        }
    }
    Ok(counts)
}

#[test]
#[ignore = "needs Yosys in VERILOX_YOSYS"]
fn rtlil_matches_constant_evaluation() {
    if std::env::var_os("VERILOX_YOSYS").is_none() {
        eprintln!("skipped: no VERILOX_YOSYS");
        return;
    }
    let total = check_random(&compare_rtlil);
    assert!(
        total.unknown * 10 < total.outputs,
        "{} unknown",
        total.unknown
    );
}

/// A statement that assigns `y`, `t` or `m` only on some paths.
fn partial(w: &mut Writer, kinds: u32) -> String {
    let names = ["a", "b", "c", "t", "y"];
    let (e, f) = (w.expression(2, &names), w.expression(2, &names));
    let when =
        w.r.pick(&["a[0]", "b[1]", "(c > t)", "y[1]", "(a[1] && !b[0])", "t"]);
    match w.r.below(kinds) {
        0 => format!("if ({when}) y = {e};"),
        1 => format!("if ({when}) y[2:1] = {e}; else t = {f};"),
        2 => {
            format!("case (b[1:0]) 0: y = {e}; 1: t = y; 2: begin y = {f}; t = y ^ t; end endcase")
        }
        3 => format!("y[a[1:0]] = {e};"),
        4 => format!("if ({when}) begin t = y; y = {f}; end"),
        5 => format!("t = {{y[0], t[2:1]}}; y[1] = {e};"),
        6 => format!("m[a[0]][b[1:0]] = {e}; if ({when}) y = m[1];"),
        _ => format!("if ({when}) m[c[0]][a[1:0] +: 2] = {e}; else m[1] = {f};"),
    }
}

/// The value that bits `lsb..lsb + width` of a signal get from `n` when they
/// had `old`.
fn stored(values: &Values, n: &NodeRef, lsb: u32, width: u32, old: &LogicVec) -> LogicVec {
    match &**n {
        Node::Hold => old.part_select(Some(i64::from(lsb)), width),
        Node::Mux {
            cond,
            then_value,
            else_value,
            ..
        } if n.holds() => match values.of(cond).to_bool() {
            Some(true) => stored(values, then_value, lsb, width, old).resize(width),
            Some(false) => stored(values, else_value, lsb, width, old).resize(width),
            None => LogicVec::xs(width),
        },
        Node::Slice {
            base,
            lsb: from,
            width: own,
            ..
        } if n.holds() => {
            let total = base.width().unwrap_or(from + own);
            let base = stored(values, base, lsb - from, total, old);
            base.part_select(Some(i64::from(*from)), *own)
        }
        Node::Op { args, .. } if n.holds() => {
            let mut low = lsb;
            let mut parts = Vec::new();
            for a in args.iter().rev() {
                let own = a.width().unwrap();
                parts.insert(0, stored(values, a, low, own, old));
                low += own;
            }
            LogicVec::concat(&parts).unwrap()
        }
        _ => values.of(n),
    }
}

/// Procedures that assign variables only on some paths, and read them before
/// and after that, against a function that is given what they had before.
#[test]
fn paths_without_an_assignment_keep_the_value_before() {
    let mut r = Random(3);
    let mut text = String::new();
    let mut bodies = Vec::new();
    for i in 0..800 {
        let clocked = i % 2 == 1;
        let mut w = Writer::small(&mut r);
        let [a, b, c, t, y] = [0, 1, 2, 3, 4].map(|k| w.types[k].text());
        let [mut body, mut now, mut late, mut own] = [(); 4].map(|()| String::new());
        for s in 0..2 + w.r.below(3) {
            if !clocked || w.r.below(3) > 0 {
                let assign = partial(&mut w, if clocked { 6 } else { 8 });
                body = body + &assign + " ";
                now = now + &assign + " ";
                continue;
            }
            let (target, ty) = match w.r.below(4) {
                0 => ("y", y.as_str()),
                1 => ("t", t.as_str()),
                2 => ("y[2:1]", "logic [1:0]"),
                _ => ("t[1:0]", "logic [1:0]"),
            };
            let e = w.expression(2, &["a", "b", "t", "y"]);
            let when = w.r.pick(&["a[1]", "!b[0]", "y[0]", "(t > c)"]);
            let _ = write!(body, "if ({when}) {target} <= {e}; ");
            let _ = write!(own, "logic n{s}; {ty} v{s}; ");
            let _ = write!(now, "n{s} = {when}; v{s} = {e}; ");
            let _ = write!(late, "if (n{s}) {target} = v{s}; ");
        }
        let last = w.expression(2, &["a", "y", "t"]);
        let process = match clocked {
            true => format!("always_ff @(posedge clk) begin {body} z <= {last}; end"),
            false => format!("always_comb begin {body} z = {last}; end"),
        };
        let n = [(); 6].map(|()| r.below(256));
        let _ = write!(
            text,
            "module p{i} (input logic clk, input {a} a, input {b} b, input {c} c);
               typedef {a} a_t; typedef {t} t_t;
               {y} y; {t} t; logic [6:0] z; logic [1:0][3:0] m;
               {process}
               localparam {a} A = {}; localparam {b} B = {}; localparam {c} C = {};
               localparam {y} Y = {}; localparam {t} T = {}; localparam logic [1:0][3:0] M = {};
               localparam int N = $bits(y) + $bits(t) + 15;
               function automatic logic [N-1:0] f(input {a} a, input {b} b, input {c} c);
                 {y} y; {t} t; logic [6:0] z; logic [1:0][3:0] m; {own}
                 begin y = Y; t = T; m = M; {now} z = {last}; {late} return {{y, t, z, m}}; end
               endfunction
               localparam logic [N-1:0] R = f(A, B, C);
             endmodule\n",
            n[0], n[1], n[2], n[3], n[4], n[5]
        );
        bodies.push(format!("{:?} {n:?} {process}", [a, b, c, t, y]));
    }
    let built = Built::new(text).unwrap();
    let (design, df) = (&built.design, &built.df);
    let mut checked = 0;
    for &top in &design.tops {
        let inst = &design[top];
        let id = SignalId::new(top, 0);
        let constant = |name: &str| {
            let p = inst.params.iter().find(|p| p.name == name).unwrap();
            match &p.value {
                ParamValue::Value(Value::Logic(v), _) => v.clone().with_signed(false),
                other => panic!("{other:?}"),
            }
        };
        let before = ["a", "b", "c", "y", "t", "m"]
            .map(|s| (signal(inst, id, s), constant(&s.to_uppercase())));
        let of = |s: SignalId| {
            let known = before.iter().find(|i| i.0 == s);
            known.map_or(LogicVec::xs(7), |i| i.1.clone())
        };
        let values = Values::new(df, &before);
        let expected = constant("R");
        let mut low = 0;
        for name in ["m", "z", "t", "y"] {
            let s = signal(inst, id, name);
            let old = of(s);
            let width = i64::from(old.width());
            low += width;
            // A write at a run-time index is one to a memory.
            if df.drivers_of(s).any(|d| d.kind == DriverKind::Memory) {
                continue;
            }
            let body = &bodies[inst.definition[1..].parse::<usize>().unwrap()];
            let mut found = old.clone();
            for d in df.drivers_of(s) {
                let v = stored(&values, &d.value, d.lsb, d.width, &old).resize(d.width);
                (0..d.width).for_each(|b| found.set(d.lsb + b, v.get(b)));
            }
            let expected = expected.part_select(Some(low - width), found.width());
            if found.is_known() {
                assert_eq!(
                    found.to_binary_string(),
                    expected.to_binary_string(),
                    "{name} of {body}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 2400, "{checked}");
}
