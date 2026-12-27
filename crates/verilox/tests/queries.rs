// SPDX-License-Identifier: Apache-2.0
//! Bit-level queries and source input on small designs.

use std::collections::BTreeSet;

use verilox::analysis::{Dataflow, SignalBits};
use verilox::Compiled;

#[allow(clippy::unwrap_used)] // only tests call it
fn compile(text: &str) -> Compiled {
    let mut sources = verilox::Sources::default();
    sources.texts = vec![("t.sv".into(), text.into())];
    let c = verilox::compile(&sources).unwrap();
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    c
}

#[allow(clippy::unwrap_used)] // only tests call it
fn find(c: &Compiled, text: &str) -> SignalBits {
    SignalBits::find(&c.design, text).unwrap()
}

fn names(c: &Compiled, bits: &[SignalBits]) -> Vec<String> {
    bits.iter().map(|b| b.name(&c.design)).collect()
}

fn fan_in(c: &Compiled, df: &Dataflow, of: &str, stop: &[&str]) -> Vec<String> {
    let stop: BTreeSet<_> = stop.iter().map(|s| find(c, s).signal).collect();
    names(c, &df.fan_in_bits(find(c, of), &stop).bits)
}

fn fan_out(c: &Compiled, df: &Dataflow, of: &str, stop: &[&str]) -> Vec<String> {
    let stop: BTreeSet<_> = stop.iter().map(|s| find(c, s).signal).collect();
    names(c, &df.fan_out_bits(&c.design, find(c, of), &stop))
}

const BUS: &str = "module inv #(W = 1) (input [W-1:0] a, output [W-1:0] y);
  assign y = ~a;
endmodule
module top (input [7:0] a, b, input clk, output [7:0] y, s, output logic [3:0] q);
  wire [15:0] bus = {b, a};
  wire [7:0] n;
  inv #(8) u (.a(bus[11:4]), .y(n));
  assign y = n;
  assign s = a + b;
  always_ff @(posedge clk) q <= n[3:0];
endmodule";

#[test]
fn signed_index_selects_below_zero() {
    let c = compile(
        "module t (input logic signed [2:0] i, input logic [3:-4] a, input logic [7:0] w [-2:1],
           output logic x, output logic [7:0] y);
           assign x = a[i];
           assign y = w[i[1:0] - 2'sd2];
           always_comb z = w[i];
           logic [7:0] z;
         endmodule",
    );
    let held = |i: u64| {
        let i = (
            find(&c, "t.i"),
            verilox::value::LogicVec::from_u64(3, i, false),
        );
        c.dataflow().with_constants(&[i])
    };
    let df = held(5);
    assert_eq!(fan_in(&c, &df, "t.x", &[]), ["t.a[-3]"]);
    let df = held(7);
    assert_eq!(fan_in(&c, &df, "t.x", &[]), ["t.a[-1]"]);
    assert_eq!(fan_in(&c, &df, "t.y", &[]), ["t.w[1]"]);
    assert_eq!(fan_in(&c, &df, "t.z", &[]), ["t.w[-1]"]);
    let df = held(3);
    assert_eq!(fan_in(&c, &df, "t.x", &[]), ["t.a[3]"]);
}

#[test]
fn cones_follow_bits() {
    let c = compile(BUS);
    let df = c.dataflow();
    assert_eq!(fan_in(&c, &df, "top.y[3:0]", &[]), ["top.a[7:4]"]);
    assert_eq!(fan_in(&c, &df, "top.y[4]", &[]), ["top.b[0]"]);
    assert_eq!(fan_in(&c, &df, "top.y[4:3]", &[]), ["top.a[7]", "top.b[0]"]);
    assert_eq!(fan_in(&c, &df, "top.y[4:3]", &["top.n"]), ["top.n[4:3]"]);
    assert_eq!(
        fan_in(&c, &df, "top.s[1]", &[]),
        ["top.a[1:0]", "top.b[1:0]"]
    );
    assert_eq!(fan_in(&c, &df, "top.q[0]", &[]), ["top.a[4]"]);
    assert_eq!(
        fan_out(&c, &df, "top.a[4]", &[]),
        ["top.y[0]", "top.s[7:4]", "top.q[0]"]
    );
    assert_eq!(fan_out(&c, &df, "top.b[7:4]", &[]), ["top.s[7:4]"]);
    assert_eq!(
        fan_out(&c, &df, "top.b[3]", &["top.n"]),
        ["top.s[7:3]", "top.n[7]"]
    );
    assert_eq!(fan_out(&c, &df, "top.clk", &[]), ["top.q"]);
}

#[test]
fn paths_have_the_fewest_drivers() {
    let c = compile(BUS);
    let df = c.dataflow();
    let path = |from, to, registers| -> Option<Vec<String>> {
        let steps = df.path(find(&c, from), find(&c, to), registers)?;
        Some(steps.iter().map(|s| s.bits.name(&c.design)).collect())
    };
    let steps = [
        "top.bus[7]",
        "top.u.a[3]",
        "top.u.y[3]",
        "top.n[3]",
        "top.y[3]",
    ];
    assert_eq!(path("top.a", "top.y[3]", false).unwrap(), steps);
    assert_eq!(path("top.a[7]", "top.y[4]", false), None);
    assert_eq!(path("top.clk", "top.q", true), None);

    let c = compile(
        "module top (input clk, d, output logic q);
           logic r;
           always_ff @(posedge clk) begin r <= d; q <= r; end
         endmodule",
    );
    let df = c.dataflow();
    let (d, q) = (find(&c, "top.d"), find(&c, "top.q"));
    assert_eq!(df.path(d, q, false), None);
    assert_eq!(df.path(d, q, true).unwrap().len(), 2);
}

#[test]
fn interface_ports_of_a_top_module_are_its_inputs_and_outputs() {
    let c = compile(
        "interface bus #(parameter W = 4) (input clk);
  logic [W-1:0] d; logic ready; logic [1:0] user;
  modport slave (input clk, d, output ready);
endinterface
module top (bus.slave s, bus x [2], output logic [3:0] q);
  if (s.W == 4) always_ff @(posedge s.clk) q <= s.d & {4{x[1].user[0]}};
  assign s.ready = |q, x[1].user[1] = q[0];
endmodule",
    );
    let messages: Vec<_> = c.design.diagnostics.iter().map(|d| &d.message).collect();
    assert!(messages.is_empty(), "{messages:?}");
    let df = verilox::analysis::analyze(&c.design);
    assert!(df.diagnostics.is_empty(), "{:?}", df.diagnostics);
    assert_eq!(
        fan_in(&c, &df, "top.q", &[]),
        ["top.s.d", "top.x[1].user[0]"]
    );
    assert_eq!(fan_out(&c, &df, "top.s.d", &[]), ["top.q"]);
    assert_eq!(df.registers.len(), 1);
    let rtlil = verilox::codegen::emit_rtlil(&c.design);
    assert!(rtlil.diagnostics.is_empty(), "{:?}", rtlil.diagnostics);
    let port = |direction: &str, name: &str| {
        let mut lines = rtlil.text.lines();
        lines.any(|l| l.contains(direction) && l.ends_with(name))
    };
    assert!(port("input", r"\s.clk") && port("input", r"\s.d"));
    assert!(port("output", r"\s.ready"));
    assert!(port("output", r"\x[1].user") && port("input", r"\x[1].user.in"));
}

#[test]
fn bits_have_declared_names() {
    let c = compile(
        "typedef struct packed {logic v; logic [0:3] d;} e_t;
         typedef struct {logic [7:0] w; e_t e[2];} u_t;
         module top (input e_t [3:1] p, input u_t u, input logic [7:0] m [4:7], input x);
         endmodule",
    );
    let same = |text: &str, lsb: u32, width: u32| {
        let bits = find(&c, text);
        assert_eq!((bits.lsb, bits.width), (lsb, width), "{text}");
        assert_eq!(bits.name(&c.design), text);
    };
    same("top.p", 0, 15);
    same("top.p[1]", 0, 5);
    same("top.p[3:2]", 5, 10);
    same("top.p[2].v", 9, 1);
    same("top.p[2].d", 5, 4);
    same("top.p[2].d[3]", 5, 1);
    same("top.p[2].d[1:2]", 6, 2);
    same("top.p[2][4:2]", 7, 3);
    same("top.p{5:4}", 4, 2);
    same("top.m[4]", 24, 8);
    same("top.m[6:7]", 0, 16);
    same("top.m[7][2]", 2, 1);
    same("top.u.w", 10, 8);
    same("top.u.e[1].v", 4, 1);
    same("top.x", 0, 1);
    for wrong in [
        "top",
        "top.z",
        "top.x[0]",
        "top.p[4]",
        "top.p[2].z",
        "top.m[",
        "top.m[7][9]",
        "top.p[3:2].v",
        "top.x\u{e9}",
        "top.p[1]\u{e9}",
        "top.p[1]x3}",
    ] {
        assert_eq!(SignalBits::find(&c.design, wrong), None, "{wrong}");
    }
}

#[test]
fn file_lists_are_read_from_their_folder() {
    let dir = std::env::temp_dir().join(format!("verilox-list-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("rtl/inc")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write(
        "rtl/top.v",
        "`include \"w.vh\"\nmodule top #(N = 1) (output [`W-1:0] y);\n  cell_x u (y[0]);\nendmodule\n",
    );
    write("rtl/inc/w.vh", "`ifdef WIDE\n`define W `WIDE\n`endif\n");
    write("cells.v", "module cell_x #(M = 1) (output y);\nendmodule\n");
    write(
        "all.f",
        "// everything\n-f rtl/rtl.f -v cells.v\n-Wall --top top\n-GN=3 -G u.M=\"4 + 1\"\n",
    );
    write("rtl/rtl.f", "+incdir+inc +define+WIDE=5\ntop.v\n");
    write("loop.f", "-f loop.f\n");
    let mut sources = verilox::Sources::default();
    sources.read_file_list(dir.join("all.f")).unwrap();
    let c = verilox::compile(&sources).unwrap();
    let own = sources.read_file_list(dir.join("loop.f")).unwrap_err();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!c.has_errors(), "{:?}", c.diagnostics);
    assert_eq!(sources.tops, ["top"]);
    let given = sources.parameters.iter().map(|(n, v)| format!("{n}={v}"));
    assert_eq!(given.collect::<Vec<_>>(), ["N=3", "u.M=\"4 + 1\""]);
    assert_eq!(find(&c, "top.y[4:0]").width, 5);
    assert!(own.to_string().contains("includes itself"), "{own}");
}

#[test]
fn library_folders_give_what_the_design_lacks() {
    let dir = std::env::temp_dir().join(format!("verilox-folders-{}", std::process::id()));
    for folder in ["one", "two"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
    }
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write(
        "top.sv",
        "`define W 3\nmodule top import types::*; (bus_if.reader b, output word_t y);
  outer u (y);\nendmodule\nmodule own; endmodule\n",
    );
    write(
        "one/outer.v",
        "module outer (output [`W-1:0] y); inner i (y); own o (); endmodule",
    );
    write("two/outer.v", "module outer; missing m (); endmodule");
    write(
        "two/inner.sv",
        "module inner (output logic [2:0] y); endmodule",
    );
    write("two/inner.vh", "not Verilog");
    write("two/own.v", "not Verilog");
    write("two/never_used.v", "not Verilog");
    write(
        "two/types.sv",
        "package types; typedef logic [2:0] word_t; endpackage",
    );
    write(
        "two/bus_if.sv",
        "interface bus_if; logic r; modport reader (input r); endinterface",
    );
    write(
        "cells.v",
        "module spare; absent a (); endmodule module own; unused u (); endmodule
module cell_top; inner i (); endmodule",
    );
    write("two/word_t.sv", "not Verilog");
    write("two/unused.v", "not Verilog");
    write(
        "old.sv",
        "module old (b, y); bus_if b; output y; assign y = b.r; endmodule",
    );
    write("all.f", "top.sv -y one -y two -v cells.v");
    write("only_v.f", "-f all.f +libext+.v");
    write("old.f", "old.sv -y two");
    let compile = |list: &str, top: &str| {
        let mut sources = verilox::Sources::default();
        sources.read_file_list(dir.join(list)).unwrap();
        sources.tops = vec![top.into()];
        verilox::compile(&sources).unwrap()
    };
    let (all, only_v) = (compile("all.f", "top"), compile("only_v.f", "top"));
    let others = [("all.f", "cell_top"), ("old.f", "inner"), ("old.f", "old")];
    let others = others.map(|(list, top)| compile(list, top));
    std::fs::remove_dir_all(&dir).unwrap();
    for c in others.iter().chain([&all]) {
        assert!(!c.has_errors(), "{:?}", c.diagnostics);
    }
    assert_eq!(find(&all, "top.u.i.y[2:0]").width, 3);
    let codes = only_v.diagnostics.iter().map(|d| d.code.as_str());
    assert!(codes.into_iter().any(|c| c == "E-UNKNOWN-MODULE"));
}

#[allow(clippy::unwrap_used)] // only tests call it
fn folder(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

#[test]
fn a_text_is_read_in_place_of_the_file_it_names() {
    let top = "`include \"w.vh\"\nmodule top (output [`W-1:0] y); leaf u (y[0]); endmodule";
    let leaf = "module leaf (output y); endmodule";
    let files = [("top.v", top), ("leaf.v", leaf), ("w.vh", "`define W 3")];
    let dir = folder("texts", &files);
    let path = |name: &str| dir.join(name);
    let text = |name: &str, text: &str| (path(name).to_string_lossy().into_owned(), text.into());
    let edited = "module leaf (output y); wire edited; endmodule";
    let compile = |files: &[&str], libraries: &[&str], texts: Vec<(String, String)>| {
        let mut sources = verilox::Sources::default();
        sources.files = files.iter().map(|f| path(f)).collect();
        sources.libraries = libraries.iter().map(|f| path(f)).collect();
        sources.texts = texts;
        verilox::compile(&sources).unwrap()
    };
    let wide = text("w.vh", "`define W 5");
    let new = vec![
        wide.clone(),
        text("lib/../leaf.v", leaf),
        text("leaf.v", edited),
    ];
    let designs = [
        compile(&["leaf.v", "top.v"], &[], new.clone()),
        compile(&["top.v"], &["leaf.v"], new),
        compile(
            &[],
            &[],
            vec![wide, text("top.v", top), text("leaf.v", edited)],
        ),
        compile(&[], &[], vec![text("top.v", top), text("leaf.v", edited)]),
    ];
    for (c, wide) in designs.iter().zip([true, true, true, false]) {
        assert!(!c.has_errors(), "{:?}", c.diagnostics);
        assert_eq!(c.library().units.len(), 2);
        assert!(SignalBits::find(&c.design, "top.u.edited").is_some());
        let bit = SignalBits::find(&c.design, "top.y[4]");
        assert_eq!(bit.is_some(), wide);
    }
}

#[test]
fn a_text_of_a_library_is_no_source() {
    let files = [
        ("top.v", "module top (output y); leaf u (y); endmodule"),
        (
            "cell.v",
            "module leaf (\n`include \"ports.vh\"\n); endmodule",
        ),
        ("ports.vh", "output y"),
        (
            "lib/leaf.v",
            "module leaf (\n`include \"ports.vh\"\n); endmodule\nmodule spare; endmodule",
        ),
        ("lib/ports.vh", "output y"),
    ];
    let dir = folder("library_texts", &files);
    let names = |texts: &[usize], set: &dyn Fn(&mut verilox::Sources)| {
        let mut sources = verilox::Sources::default();
        let path = |i: usize| dir.join(files[i].0).to_string_lossy().into_owned();
        let texts = texts.iter().map(|&i| (path(i), files[i].1.to_string()));
        sources.texts = texts.collect();
        set(&mut sources);
        let c = verilox::compile(&sources).unwrap();
        assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
        let instances = c.design.preorder().into_iter().map(|i| &c.design[i].path);
        instances.cloned().collect::<Vec<_>>()
    };
    let file = |s: &mut verilox::Sources| s.libraries.push(dir.join("cell.v"));
    let library = |s: &mut verilox::Sources| s.library_dirs.push(dir.join("lib"));
    let designs = [
        names(&[2, 1, 0], &file),
        names(&[2, 0], &file),
        names(&[2, 0, 1], &|_| ()),
        names(&[4, 0], &library),
        names(&[3, 4, 0], &library),
    ];
    for found in designs {
        assert_eq!(found, ["top", "top.u"]);
    }
    assert_eq!(names(&[3], &library), ["leaf", "spare"]);
    let top = |s: &mut verilox::Sources| {
        s.library_dirs.push(dir.clone());
        s.tops.push("top".into());
    };
    let compiled = |set: &dyn Fn(&mut verilox::Sources)| {
        let mut sources = verilox::Sources::default();
        let path = dir.join("top.v").to_string_lossy().into_owned();
        sources.texts = vec![(path, "module top; endmodule".into())];
        set(&mut sources);
        verilox::compile(&sources).unwrap()
    };
    let library = compiled(&top).library();
    assert!(library.units.iter().all(|u| !u.library));
}
