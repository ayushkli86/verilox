// SPDX-License-Identifier: Apache-2.0
//! Clock domains of random networks of clock gates, multiplexers and
//! dividers, of which each part says what clocks go into it.

#![allow(clippy::unwrap_used, clippy::panic)] // every function here is test code

use std::collections::BTreeSet;
use std::fmt::Write;

use verilox_analysis::SignalBits;
use verilox_testkit::evaluate::{Built, Random};

const CLOCKS: u32 = 4;

/// A clock that the network makes.
#[derive(Clone)]
struct Clock {
    name: String,
    from: BTreeSet<u32>,
    /// Whether something that it is made of also clocks a register directly,
    /// which tells it from an enable.
    direct: bool,
}

struct Network {
    r: Random,
    /// Whether each input clocks a register directly.
    direct: bool,
    inputs: Vec<String>,
    body: String,
    names: u32,
}

impl Network {
    fn name(&mut self) -> String {
        self.names += 1;
        format!("w{}", self.names)
    }

    fn line(&mut self, text: String) {
        writeln!(self.body, "  {text}").unwrap();
    }

    fn input(&mut self) -> String {
        let name = format!("i{}", self.inputs.len());
        self.inputs.push(name.clone());
        name
    }

    /// What selects a clock: an input, logic or a register.
    fn select(&mut self) -> String {
        let (a, w) = (self.input(), self.name());
        match self.r.below(4) {
            0 => {
                let b = self.input();
                self.line(format!("wire {w} = {a} ^ {b};"));
            }
            1 => {
                let c = self.r.below(CLOCKS);
                self.line(format!("logic {w}; always_ff @(posedge c{c}) {w} <= {a};"));
            }
            _ => return a,
        }
        w
    }

    fn mux(&mut self, a: Clock, b: Clock) -> Clock {
        let (s, w, x, y) = (self.select(), self.name(), self.name(), self.name());
        let (p, q) = (&a.name, &b.name);
        // `(s & ~c) | (~s & c)` does not say which of the two is the clock.
        let styles = match (a.direct && b.direct, a.from.is_disjoint(&b.from)) {
            (true, _) => 9,
            (false, true) => 8,
            (false, false) => 1,
        };
        let text = match self.r.below(styles) {
            0 => format!("wire {w} = {s} ? {p} : {q};"),
            1 => format!("wire {w} = ({s} & {p}) | (~{s} & {q});"),
            2 => format!("wire {x} = ~({s} & {p}), {y} = ~(~{s} & {q}), {w} = ~({x} & {y});"),
            3 => format!("logic {w}; always_comb if ({s}) {w} = {p}; else {w} = {q};"),
            4 => format!("wire {w} = ({p} | ~{s}) & ({q} | {s});"),
            5 => format!("wire {w}; mux u_{w} ({p}, {q}, {s}, {w});"),
            6 => format!("wire [1:0] {x} = {{{p}, {q}}}; wire {w} = {x}[{s}];"),
            7 => format!("wire {x} = ~{s}, {w} = (({s} == 1'b1) & {p}) | ({x} & {q});"),
            _ => {
                let t = self.select();
                format!("wire {w} = ({s} ? {p} : 1'b0) | ({t} ? {q} : 1'b0);")
            }
        };
        self.line(text);
        Clock {
            name: w,
            from: &a.from | &b.from,
            direct: a.direct || b.direct,
        }
    }

    fn gate(&mut self, a: Clock) -> Clock {
        let (e, w, x) = (self.input(), self.name(), self.name());
        let p = &a.name;
        let text = match self.r.below(if a.direct { 6 } else { 3 }) {
            0 => format!("wire {w}; icg u_{w} ({p}, {e}, te, {w});"),
            1 => format!("logic {x}; always_ff @(negedge {p}) {x} <= {e}; wire {w} = {p} & {x};"),
            2 => {
                format!("logic {x}; always_latch if (~{p}) {x} = {e}; wire {w} = {p} & ({x} | te);")
            }
            3 => format!("wire {w} = {p} & {e};"),
            4 => format!("wire {w} = {p} | {e};"),
            _ => format!("wire {w} = {e} ? {p} : 1'b1;"),
        };
        self.line(text);
        Clock { name: w, ..a }
    }

    fn clock(&mut self, depth: u32) -> Clock {
        let kind = if depth == 0 { 0 } else { self.r.below(16) };
        if kind < 2 {
            let c = self.r.below(CLOCKS);
            return Clock {
                name: format!("c{c}"),
                from: [c].into(),
                direct: self.direct,
            };
        }
        let a = self.clock(depth - 1);
        let (p, w) = (&a.name, self.name());
        let (text, direct) = match kind {
            2..=9 => {
                let b = self.clock(depth - 1);
                return self.mux(a, b);
            }
            10..=12 => return self.gate(a),
            13 => (
                format!("logic {w}; always_ff @(posedge {p}) {w} <= ~{w};"),
                false,
            ),
            14 => (format!("wire {w} = ~{p};"), a.direct),
            _ => (format!("wire {w} = {p} ^ 1'b1;"), a.direct),
        };
        self.line(text);
        Clock {
            name: w,
            direct,
            ..a
        }
    }
}

#[test]
fn domains_are_the_clocks_that_networks_are_made_of() {
    let mut text = String::from(
        "module mux (input a, b, s, output y); assign y = s ? a : b; endmodule
module icg (input c, e, te, output g);
  logic l;
  always_latch if (!c) l = e | te;
  assign g = c & l;
endmodule\n",
    );
    let mut expected = Vec::new();
    for i in 0..1000 {
        let mut n = Network {
            r: Random(i),
            direct: i % 2 == 0,
            inputs: Vec::new(),
            body: String::new(),
            names: 0,
        };
        let depth = 1 + n.r.below(4);
        let clock = n.clock(depth);
        n.line(format!(
            "logic q; always_ff @(posedge {}) q <= d;",
            clock.name
        ));
        let direct = if n.direct { CLOCKS } else { 0 };
        for c in 0..direct {
            n.line(format!("logic r{c}; always_ff @(posedge c{c}) r{c} <= d;"));
        }
        let inputs: String = n.inputs.iter().map(|i| format!("{i}, ")).collect();
        let header = format!("module m{i} (input {inputs}c0, c1, c2, c3, te, d);");
        writeln!(text, "{header}\n{}endmodule", n.body).unwrap();
        expected.push((format!("m{i}"), clock.from, n.body));
    }
    let built = Built::new(text).unwrap();
    let (design, df) = (&built.design, &built.df);
    let domains = df.clock_domains(&[]);
    for (module, clocks, body) in expected {
        let q = SignalBits::find(design, &format!("{module}.q")).unwrap();
        let holds = |r: &usize| df.drivers[df.registers[*r].driver].signal == q.signal;
        let found = domains.iter().find(|d| d.registers.iter().any(holds));
        let found: Vec<String> = found
            .unwrap()
            .clocks
            .iter()
            .map(|c| c.name(design))
            .collect();
        let clocks: Vec<String> = clocks.iter().map(|c| format!("{module}.c{c}")).collect();
        assert_eq!(found, clocks, "\n{body}");
    }
}
