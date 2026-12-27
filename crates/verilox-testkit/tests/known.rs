// SPDX-License-Identifier: Apache-2.0
//! State machines that are written in many ways from the same random graph.

#![allow(clippy::unwrap_used, clippy::panic)] // every function here is test code

use std::fmt::Write;

use verilox_analysis::{state_machines, Dataflow, StateMachine};
use verilox_const::LogicVec;
use verilox_elab::{Design, SignalId};
use verilox_testkit::evaluate::{number, signal, Built, Random, Values};

const INPUT_BITS: u32 = 5;

/// Bits of the input that are looked at, and the value they need to have.
struct Test {
    mask: u32,
    value: u32,
}

/// What a state does, the first branch whose test holds. The last one has no
/// test. It stays when none has one or the branch leads to itself.
type Arm = Vec<(Option<Test>, usize)>;

struct Graph {
    codes: Vec<u32>,
    width: u32,
    arms: Vec<Arm>,
    /// Whether the reset, to state 0, waits for the clock.
    sync: bool,
}

impl Graph {
    fn random(r: &mut Random) -> Graph {
        let width = 2 + r.below(3);
        let count = (3 + r.below(6)).min(1 << width) as usize;
        let mut codes: Vec<u32> = (0..1 << width).collect();
        for i in 0..count {
            let other = i + r.below((codes.len() - i) as u32) as usize;
            codes.swap(i, other);
        }
        codes.truncate(count);
        let mut arms: Vec<Arm> = Vec::new();
        for _ in 0..count {
            let mut free: Vec<u32> = (0..INPUT_BITS).collect();
            let mut arm = Vec::new();
            for _ in 0..r.below(3) {
                let mut mask = 0;
                for _ in 0..1 + r.below(2) {
                    mask |= 1 << free.remove(r.below(free.len() as u32) as usize);
                }
                let value = r.below(1 << INPUT_BITS) & mask;
                arm.push((Some(Test { mask, value }), r.below(count as u32) as usize));
            }
            if r.below(4) > 0 {
                arm.push((None, r.below(count as u32) as usize));
            }
            arms.push(arm);
        }
        // Each state is a target of one before it.
        let mut children = vec![0; count];
        for i in 1..count {
            let few: Vec<usize> = (0..i).filter(|p| children[*p] < INPUT_BITS).collect();
            let from = few[r.below(few.len() as u32) as usize];
            let mask = 1 << children[from];
            children[from] += 1;
            arms[from].retain(|(t, _)| t.as_ref().is_none_or(|t| t.mask & mask == 0));
            let value = r.below(2) * mask;
            arms[from].insert(0, (Some(Test { mask, value }), i));
        }
        let sync = r.below(2) == 0;
        Graph {
            codes,
            width,
            arms,
            sync,
        }
    }

    fn next(&self, state: usize, input: u32) -> usize {
        let holds = |t: &Option<Test>| t.as_ref().is_none_or(|t| input & t.mask == t.value);
        let taken = self.arms[state].iter().find(|(t, _)| holds(t));
        taken.map_or(state, |(_, to)| *to)
    }
}

fn condition(t: &Test) -> String {
    let bits = (0..INPUT_BITS).filter(|b| t.mask >> b & 1 == 1);
    let bits = bits.map(|b| format!("{}x[{b}]", if t.value >> b & 1 == 1 { "" } else { "!" }));
    bits.collect::<Vec<_>>().join(" && ")
}

/// The branches of a state, with `to` for the assignment of a new state.
fn branches(arm: &Arm, to: &dyn Fn(usize) -> String) -> String {
    let mut out = String::new();
    for (test, state) in arm {
        match test {
            Some(t) => write!(out, "if ({}) {} else ", condition(t), to(*state)).unwrap(),
            None => out.push_str(&to(*state)),
        }
    }
    if arm.last().is_none_or(|(t, _)| t.is_some()) {
        out.push(';');
    }
    out
}

/// A process that loads the next state, given what does so without a reset.
fn clocked(g: &Graph, reg: &str, reset: &str, body: &str) -> String {
    let edge = if g.sync { "" } else { " or posedge rst" };
    format!("always_ff @(posedge clk{edge}) if (rst) {reg} <= {reset}; else begin {body} end")
}

/// The arms in the order of their codes, with the code below each.
fn sorted(g: &Graph) -> Vec<usize> {
    let mut order: Vec<usize> = (0..g.codes.len()).collect();
    order.sort_by_key(|i| g.codes[*i]);
    order
}

/// A test of one bit after the other.
fn tree(g: &Graph, states: &[usize], bit: u32, to: &dyn Fn(usize) -> String) -> String {
    match states {
        [] => ";".into(),
        [one] => format!("begin {} end", branches(&g.arms[*one], to)),
        _ => {
            let set = |i: &&usize| g.codes[**i] >> bit & 1 == 1;
            let ones: Vec<usize> = states.iter().filter(set).copied().collect();
            let zeros: Vec<usize> = states.iter().filter(|i| !set(i)).copied().collect();
            let (a, b) = (tree(g, &ones, bit + 1, to), tree(g, &zeros, bit + 1, to));
            format!("if (s[{bit}]) begin {a} end else begin {b} end")
        }
    }
}

const STYLES: usize = 16;

/// The text of a module after its ports, and the codes of its states.
fn body(g: &Graph, style: usize) -> (String, Vec<u32>) {
    let w = g.width;
    let own = g.codes.clone();
    let all = 0..g.codes.len();
    let code = |i: usize| format!("{w}'d{}", g.codes[i]);
    let loads = |i: usize| format!("s <= {};", code(i));
    let sets = |i: usize| format!("n = {};", code(i));
    let case = |head: &str, label: &dyn Fn(usize) -> String, to: &dyn Fn(usize) -> String| {
        let arms = all.clone().map(|i| {
            let arm = branches(&g.arms[i], to);
            format!("{}: begin {arm} end", label(i))
        });
        format!("{head} {} endcase", arms.collect::<Vec<_>>().join(" "))
    };
    let chain = |order: &[usize], test: &dyn Fn(usize) -> String, to: &dyn Fn(usize) -> String| {
        let arms = order.iter().enumerate().map(|(at, i)| {
            let arm = branches(&g.arms[*i], to);
            format!("if ({}) begin {arm} end", test(at))
        });
        arms.collect::<Vec<_>>().join(" else ")
    };
    let one = |body: String| clocked(g, "s", &code(0), &body);
    let two = |body: String| {
        let load = clocked(g, "s", &code(0), "s <= n;");
        format!("logic [{w}-1:0] n; always_comb begin n = s; {body} end {load}")
    };
    let order = sorted(g);
    let next_code = |at: usize| order.get(at + 1).map_or(1 << w, |i| g.codes[*i]);
    let text = match style {
        0 => one(case("case (s)", &code, &loads)),
        1 => two(case("unique case (s)", &code, &sets)),
        2 => one(chain(
            &all.collect::<Vec<_>>(),
            &|i| format!("s == {}", code(i)),
            &loads,
        )),
        3 => one(chain(
            &order,
            &|at| format!("s < {}", next_code(at)),
            &loads,
        )),
        4 => two(chain(
            &order,
            &|at| format!("s <= {}", next_code(at) - 1),
            &sets,
        )),
        5 => {
            let names: Vec<String> = all.map(|i| format!("S{i} = {}", code(i))).collect();
            let last = names.len() - 1;
            let to = |from: usize, i: usize| match (from + 1 == i) || (from == last && i == 0) {
                true => "t <= t.next();".to_string(),
                false => format!("t <= S{i};"),
            };
            let arms = (0..=last).map(|i| {
                let arm = branches(&g.arms[i], &|to_state| to(i, to_state));
                format!("S{i}: begin {arm} end")
            });
            let arms = format!("case (t) {} endcase", arms.collect::<Vec<_>>().join(" "));
            format!(
                "enum logic [{w}-1:0] {{{}}} t; assign s = t; {}",
                names.join(", "),
                clocked(g, "t", "S0", &arms)
            )
        }
        6 => {
            let to = |i: usize| format!("r.t <= {};", code(i));
            let arms = case("case (r.t)", &code, &to);
            format!(
                "struct packed {{logic [2:0] u; logic [{w}-1:0] t; logic v;}} r;
                 assign s = r.t; always_ff @(posedge clk) r.u <= x[2:0]; {}",
                clocked(g, "r.t", &code(0), &arms)
            )
        }
        7 => {
            let to = |i: usize| format!("r[1] <= {};", code(i));
            let arms = case("case (r[1])", &code, &to);
            format!(
                "logic [{w}-1:0] r [3]; assign s = r[1]; {}",
                clocked(g, "r[1]", &code(0), &arms)
            )
        }
        8 => one(tree(g, &all.collect::<Vec<_>>(), 0, &loads)),
        9 => {
            let arms = case("case (s)", &code, &sets);
            format!(
                "logic [{w}-1:0] n; always_comb begin n = s; {arms} end
                 store{} #({w}, {}) store (.clk, .rst, .d(n), .q(s));",
                if g.sync { "_sync" } else { "" },
                code(0)
            )
        }
        10 => {
            let mut arms = String::new();
            for (i, arm) in g.arms.iter().enumerate() {
                for (test, to) in arm {
                    let digit = |b: u32| match test {
                        Some(t) if t.mask >> b & 1 == 1 => (b'0' + (t.value >> b & 1) as u8).into(),
                        _ => '?',
                    };
                    let digits: String = (0..INPUT_BITS).rev().map(digit).collect();
                    let all = w + INPUT_BITS;
                    let label = format!("{all}'b{:0w$b}{digits}", g.codes[i], w = w as usize);
                    write!(arms, "{label}: {} ", loads(*to)).unwrap();
                }
            }
            one(format!("casez ({{s, x}}) {arms} default: ; endcase"))
        }
        11 => {
            let first = |i: usize| {
                let at = order.iter().position(|o| *o == i).unwrap();
                let low = at.checked_sub(1).map_or(0, |b| g.codes[order[b]] + 1);
                format!("[{low}:{}]", g.codes[i])
            };
            one(case("case (s) inside", &first, &loads))
        }
        12 => {
            let mut text = "s".to_string();
            for (i, arm) in g.arms.iter().enumerate() {
                let mut value = code(i);
                for (test, to) in arm.iter().rev() {
                    value = match test {
                        Some(t) => format!("({}) ? {} : ({value})", condition(t), code(*to)),
                        None => code(*to),
                    };
                }
                text = format!("(s == {}) ? ({value}) : ({text})", code(i));
            }
            let load = clocked(g, "s", &code(0), "s <= n;");
            format!("wire [{w}-1:0] n = {text}; {load}")
        }
        13 => {
            let arms = case("case (s)", &code, &|i| format!("return {};", code(i)));
            let load = clocked(g, "s", &code(0), "s <= f(s, x);");
            format!(
                "function automatic [{w}-1:0] f(input [{w}-1:0] s, input [4:0] x);
                   {arms} return s;
                 endfunction {load}"
            )
        }
        14 => {
            let tests: Vec<String> = all
                .clone()
                .rev()
                .map(|i| format!("s == {}", code(i)))
                .collect();
            let count = tests.len();
            format!(
                "wire first = s == {}; wire [{count}-1:0] is = {{{}}}; {}",
                code(0),
                tests.join(", "),
                one(chain(
                    &all.collect::<Vec<_>>(),
                    &|i| if i == 0 {
                        "first".into()
                    } else {
                        format!("is[{i}]")
                    },
                    &loads
                ))
            )
        }
        _ => {
            let w = g.codes.len();
            let hot = |i: usize| format!("{w}'d{}", 1u32 << i);
            let arms = case("unique case (1'b1)", &|i| format!("s[{i}]"), &|i| {
                format!("s <= {};", hot(i))
            });
            let codes = all.map(|i| 1 << i).collect();
            return (clocked(g, "s", &hot(0), &arms), codes);
        }
    };
    (text, own)
}

/// Compares a listing with the graph it was made from, for every input.
fn check(
    g: &Graph,
    codes: &[u32],
    m: &StateMachine,
    df: &Dataflow,
    x: SignalId,
    rst: SignalId,
) -> Result<(), String> {
    let value = |i: usize| LogicVec::from_u64(m.width, codes[i].into(), false);
    let numbers: Vec<LogicVec> = (0..codes.len()).map(value).collect();
    if m.reset.as_ref() != Some(&numbers[0]) {
        return Err(format!("reset {:?}", m.reset));
    }
    if m.states.len() != codes.len() || numbers.iter().any(|v| !m.states.contains(v)) {
        return Err(format!("states {:?}", m.states));
    }
    let mut used = vec![false; m.transitions.len()];
    for (i, from) in numbers.iter().enumerate() {
        for input in 0..1 << (INPUT_BITS + u32::from(g.sync)) {
            let reset = input >> INPUT_BITS == 1;
            let given = [
                (x, LogicVec::from_u64(INPUT_BITS, input.into(), false)),
                (rst, LogicVec::from_u64(1, reset.into(), false)),
                (m.signal, from.clone()),
            ];
            let values = Values::new(df, &given);
            let mut found = Vec::new();
            for (t, used) in m.transitions.iter().zip(&mut used) {
                let holds = |n| values.of(n).to_bool().unwrap();
                if t.source == *from && t.when.iter().all(holds) {
                    *used = true;
                    found.push(&t.target);
                }
            }
            let next = if reset { 0 } else { g.next(i, input) };
            let expected: &[&LogicVec] = if next == i { &[] } else { &[&numbers[next]] };
            if found != expected {
                return Err(format!(
                    "{from:?} with input {input:b}: {found:?}, not {expected:?}"
                ));
            }
        }
    }
    match used.iter().position(|u| !u) {
        Some(i) => Err(format!("never taken: {:?}", m.transitions[i])),
        None => Ok(()),
    }
}

fn listing(design: &Design, m: &StateMachine) -> String {
    verilox_analysis::fsm_text(design, std::slice::from_ref(m))
}

#[test]
fn state_machines_are_the_graphs_they_were_made_from() {
    let mut r = Random(number("VERILOX_SEED", 7));
    let graphs: Vec<Graph> = (0..20).map(|_| Graph::random(&mut r)).collect();
    let mut text = String::from(
        "module store #(int W = 1, logic [W-1:0] R = 0) (input logic clk, rst, input logic [W-1:0] d, output logic [W-1:0] q);
           always_ff @(posedge clk or posedge rst) if (rst) q <= R; else q <= d;
         endmodule
         module store_sync #(int W = 1, logic [W-1:0] R = 0) (input logic clk, rst, input logic [W-1:0] d, output logic [W-1:0] q);
           always_ff @(posedge clk) if (rst) q <= R; else q <= d;
         endmodule\n",
    );
    let mut bodies = Vec::new();
    for (i, g) in graphs.iter().enumerate() {
        for style in 0..STYLES {
            let (body, codes) = body(g, style);
            let w = if style == STYLES - 1 {
                g.codes.len() as u32
            } else {
                g.width
            };
            let _ = write!(
                text,
                "module m{} (input logic clk, rst, input logic [{INPUT_BITS}-1:0] x, output logic [{w}-1:0] s);
                   {body}
                 endmodule\n",
                bodies.len()
            );
            bodies.push((i, style, body, codes));
        }
    }
    let built = Built::new(text).unwrap();
    let (design, df) = (&built.design, &built.df);
    let found = state_machines(design, df);
    for &top in &design.tops {
        let inst = &design[top];
        let Some(Ok(number)) = inst.definition.strip_prefix('m').map(str::parse::<usize>) else {
            continue;
        };
        let (g, style, body, codes) = &bodies[number];
        let g = &graphs[*g];
        let id = SignalId::new(top, 0);
        let mine: Vec<&StateMachine> = found
            .iter()
            .filter(|m| m.signal.instance() == top)
            .collect();
        let [m] = mine.as_slice() else {
            panic!("{} state machines in style {style}: {body}", mine.len());
        };
        let (x, rst) = (signal(inst, id, "x"), signal(inst, id, "rst"));
        if let Err(e) = check(g, codes, m, df, x, rst) {
            panic!("style {style}: {e}\n{body}\n{}", listing(design, m));
        }
    }
}
