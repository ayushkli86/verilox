// SPDX-License-Identifier: Apache-2.0
//! Source rewriting: each test compiles real files and checks the edited
//! text, so formatting and comments that must survive are part of the
//! expected output.

use std::path::PathBuf;

use verilox::elab::Direction;
use verilox::rewrite::{RewriteError, Rewriter};
use verilox::syntax::{node_text, SyntaxKind};
use verilox::{Compiled, Sources};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn compile<T: AsRef<[u8]>>(test: &str, files: &[(&str, T)]) -> std::io::Result<(Dir, Compiled)> {
    let dir = std::env::temp_dir().join(format!("verilox-rewrite-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let mut sources = Sources::default();
    for (name, text) in files {
        let path = dir.join(name);
        std::fs::write(&path, text)?;
        if !name.ends_with(".svh") {
            sources.files.push(path);
        }
    }
    sources.include_dirs.push(dir.clone());
    let compiled = verilox::compile(&sources).map_err(std::io::Error::other)?;
    Ok((Dir(dir), compiled))
}

/// Edited files as (file name, text).
fn finish(r: Rewriter, c: &Compiled) -> Result<Vec<(String, String)>, RewriteError> {
    Ok(r.finish(c)?
        .into_iter()
        .map(|(p, t)| {
            let name = p.file_name().unwrap_or_default();
            (name.to_string_lossy().into_owned(), t)
        })
        .collect())
}

fn only(r: Rewriter, c: &Compiled) -> Result<String, RewriteError> {
    let mut out = finish(r, c)?;
    assert_eq!(out.len(), 1, "{out:?}");
    Ok(out.remove(0).1)
}

#[test]
fn rename_follows_scopes_and_keeps_formatting() {
    let src = "\
module m (input  logic [3:0] d,   // data in
          output logic [3:0] q);
  typedef struct packed { logic [3:0] d; } s_t;
  s_t s;
  function automatic logic [3:0] f(input logic [3:0] d);
    return d;
  endfunction
  for (genvar i = 0; i < 2; i++) begin : g
    logic [3:0] d;
    assign d = q;
  end
  assign s = '{d: d};
  s_t t = s_t'{default: d};
  assign q = f(d) ^ s.d;
endmodule
";
    let (_d, c) = compile("scopes", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "d", "data").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module m (input  logic [3:0] data,   // data in
          output logic [3:0] q);
  typedef struct packed { logic [3:0] d; } s_t;
  s_t s;
  function automatic logic [3:0] f(input logic [3:0] d);
    return d;
  endfunction
  for (genvar i = 0; i < 2; i++) begin : g
    logic [3:0] d;
    assign d = q;
  end
  assign s = '{d: data};
  s_t t = s_t'{default: data};
  assign q = f(data) ^ s.d;
endmodule
"
    );
}

#[test]
fn rename_leaves_the_variables_of_a_loop_header() {
    let src = "\
module m (input logic [1:0] j, output logic [1:0] q);
  always_comb for (int i = 0, j = 1; i < 2; i++, j--) q[i] = m.j[j];
endmodule
";
    let (_d, c) = compile("loop-header", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "j", "d").unwrap();
    let new = src.replace("] j,", "] d,").replace("m.j[", "m.d[");
    assert_eq!(only(r, &c).unwrap(), new);
}

#[test]
fn rename_port_updates_connections_in_instances() {
    let child = "module child (input logic a, output logic y);\n  assign y = a;\nendmodule\n";
    let top = "\
module top (input logic a, b, output logic [2:0] y);
  child u0 (.a(b), .y(y[0]));
  child u1 (.a, .y(y[1]));
  child u2 (a, y[2]);
endmodule
";
    let (_d, c) = compile("port", &[("child.sv", child), ("top.sv", top)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "child", "a", "din").unwrap();
    assert_eq!(
        finish(r, &c).unwrap(),
        [
            (
                "child.sv".to_string(),
                "module child (input logic din, output logic y);\n  assign y = din;\nendmodule\n"
                    .to_string()
            ),
            (
                "top.sv".to_string(),
                "\
module top (input logic a, b, output logic [2:0] y);
  child u0 (.din(b), .y(y[0]));
  child u1 (.din(a), .y(y[1]));
  child u2 (a, y[2]);
endmodule
"
                .to_string()
            ),
        ]
    );
}

#[test]
fn rename_parameter_updates_overrides_and_defparams() {
    let src = "\
module child #(parameter int W = 4) (output logic [W-1:0] y);
  assign y = '0;
endmodule
module top (output logic [7:0] y);
  child #(.W(8)) u0 (.y(y));
  child u1 ();
  defparam u1.W = 2;
endmodule
";
    let (_d, c) = compile("param", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "child", "W", "WIDTH").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module child #(parameter int WIDTH = 4) (output logic [WIDTH-1:0] y);
  assign y = '0;
endmodule
module top (output logic [7:0] y);
  child #(.WIDTH(8)) u0 (.y(y));
  child u1 ();
  defparam u1.WIDTH = 2;
endmodule
"
    );
}

#[test]
fn rename_signal_through_implicit_connection_and_labels() {
    let src = "\
module child (input logic a);
endmodule
module top (input logic a);
  child u (.a);
  for (genvar i = 0; i < 1; i++) begin : a_blk
  end : a_blk
endmodule
";
    let (_d, c) = compile("implicit", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "top", "a", "x").unwrap();
    r.rename(&c, "top", "a_blk", "blk").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module child (input logic a);
endmodule
module top (input logic x);
  child u (.a(x));
  for (genvar i = 0; i < 1; i++) begin : blk
  end : blk
endmodule
"
    );
}

#[test]
fn rename_refuses_names_that_would_change_meaning() {
    let src = "\
package p;
  localparam int K = 1;
endpackage
module child (input logic a);
endmodule
module m (input logic a, b);
  import p::*;
  logic [K:0] t;
  child u (.*);
  function automatic logic f(input logic c);
    return c ^ a;
  endfunction
endmodule
";
    let (_d, c) = compile("refuse", &[("m.sv", src)]).unwrap();
    let err = |module: &str, old: &str, new: &str| {
        Rewriter::new().rename(&c, module, old, new).unwrap_err()
    };
    let named = |name: &str| (String::from("m"), name.to_string());
    assert!(matches!(
        err("m", "zz", "y"),
        RewriteError::UnknownName { .. }
    ));
    assert!(
        matches!(err("m", "a", "b"), RewriteError::AlreadyDeclared { module, name, .. } if (module.clone(), name.clone()) == named("b"))
    );
    assert!(
        matches!(err("m", "a", "c"), RewriteError::AlreadyDeclared { name, .. } if name == "c")
    );
    assert!(matches!(err("m", "t", "K"), RewriteError::NameInUse { name, .. } if name == "K"));
    assert!(matches!(
        err("m", "a", "logic"),
        RewriteError::InvalidName(_)
    ));
    assert!(matches!(
        err("nope", "a", "b"),
        RewriteError::UnknownModule(_)
    ));
    assert!(matches!(
        err("child", "a", "x"),
        RewriteError::WildcardConnection { module, instance, .. } if module == "m" && instance == "u"
    ));
}

#[test]
fn rename_edits_macro_arguments_and_refuses_macro_text() {
    let src = "\
`define BUF(x) assign x = in;
`define USE assign out = in;
module m (input logic in, output logic out, w);
  `BUF(w)
  `USE
endmodule
";
    let (_d, c) = compile("macro", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "w", "wire_w").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        src.replace("w);", "wire_w);")
            .replace("`BUF(w)", "`BUF(wire_w)")
    );
    assert_eq!(
        Rewriter::new().rename(&c, "m", "out", "o").unwrap_err(),
        RewriteError::InMacro("USE".into())
    );
}

#[test]
fn rename_in_an_included_file() {
    let inc = "logic shared;\n";
    let src =
        "module m (output logic y);\n  `include \"decl.svh\"\n  assign y = shared;\nendmodule\n";
    let (_d, c) = compile("include", &[("decl.svh", inc), ("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "shared", "s").unwrap();
    assert_eq!(
        finish(r, &c).unwrap(),
        [
            (
                "m.sv".to_string(),
                "module m (output logic y);\n  `include \"decl.svh\"\n  assign y = s;\nendmodule\n"
                    .to_string()
            ),
            ("decl.svh".to_string(), "logic s;\n".to_string()),
        ]
    );
}

#[test]
fn add_port_follows_the_header_style() {
    let src = "\
module lines (
  input  logic clk, // clock
  output logic q
);
endmodule
module inline (input logic a, output logic y);
endmodule
module bare;
endmodule
module old (a, y);
  input a;
  output y;
  assign y = a;
endmodule
";
    let (_d, c) = compile("add", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.add_port(&c, "lines", Direction::In, "logic [7:0]", "d")
        .unwrap();
    r.add_port(&c, "lines", Direction::Out, "logic", "v")
        .unwrap();
    r.add_port(&c, "inline", Direction::In, "", "b").unwrap();
    r.add_port(&c, "bare", Direction::In, "logic", "a").unwrap();
    r.add_port(&c, "bare", Direction::Out, "logic", "y")
        .unwrap();
    r.add_port(&c, "old", Direction::In, "[3:0]", "b").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module lines (
  input  logic clk, // clock
  output logic q,
  input logic [7:0] d,
  output logic v
);
endmodule
module inline (input logic a, output logic y, input b);
endmodule
module bare (input logic a, output logic y);
endmodule
module old (a, y, b);
  input a;
  output y;
  input [3:0] b;
  assign y = a;
endmodule
"
    );
}

#[test]
fn add_port_checks_its_inputs() {
    let (_d, c) = compile(
        "addcheck",
        &[("m.sv", "module m (input logic a);\nendmodule\n")],
    )
    .unwrap();
    let mut r = Rewriter::new();
    let e = r
        .add_port(&c, "m", Direction::In, "logic", "a")
        .unwrap_err();
    assert!(matches!(e, RewriteError::AlreadyDeclared { .. }));
    let e = r
        .add_port(&c, "m", Direction::In, "logic [", "b")
        .unwrap_err();
    assert!(matches!(e, RewriteError::InvalidText(_)));
    r.add_port(&c, "m", Direction::In, "logic", "b").unwrap();
    let e = r
        .add_port(&c, "m", Direction::Out, "logic", "b")
        .unwrap_err();
    assert!(matches!(e, RewriteError::AlreadyDeclared { .. }));
    let e = r
        .add_port(&c, "m", Direction::Interface, "", "c")
        .unwrap_err();
    assert!(matches!(e, RewriteError::Unsupported(_)));
}

#[test]
fn remove_port_from_headers_and_instances() {
    let src = "\
module ansi (
  input  logic a, b,
  input  logic c, // kept
  output logic y  // removed
);
  assign y = a;
endmodule
module old (a, b, y);
  input a, b;
  output y;
  wire y;
endmodule
module top (input logic p, output logic q);
  ansi u0 (.a(p), .b(p), .c(p), .y(q));
  old u1 (
    .a(p), // removed
    .b(p), // kept
    .y()
  );
endmodule
";
    let (_d, c) = compile("remove", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.remove_port(&c, "ansi", "a").unwrap();
    r.remove_port(&c, "ansi", "y").unwrap();
    r.remove_port(&c, "old", "y").unwrap();
    r.remove_port(&c, "old", "a").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module ansi (
  input  logic b,
  input  logic c // kept
);
  assign y = a;
endmodule
module old (b);
  input b;
endmodule
module top (input logic p, output logic q);
  ansi u0 (.b(p), .c(p));
  old u1 (
    .b(p) // kept
  );
endmodule
"
    );
}

#[test]
fn remove_port_refuses_positional_instances() {
    let src = "\
module child (input logic a, b);
endmodule
module top (input logic p);
  child u (p, p);
endmodule
";
    let (_d, c) = compile("positional", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    assert!(matches!(
        r.remove_port(&c, "child", "a").unwrap_err(),
        RewriteError::PositionalConnection { module, instance, .. } if module == "top" && instance == "u"
    ));
    assert!(matches!(
        r.remove_port(&c, "child", "zz").unwrap_err(),
        RewriteError::NotAPort { .. }
    ));
    assert!(finish(r, &c).unwrap().is_empty());
}

#[test]
fn insert_indents_like_the_last_item() {
    let src = "\
module m (input logic a, output logic y);
    assign y = a;
endmodule
module e; endmodule
";
    let (_d, c) = compile("insert", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.insert(&c, "m", "logic t;\nalways_comb begin\n  t = a;\nend")
        .unwrap();
    r.insert(&c, "e", "wire w;").unwrap();
    assert!(matches!(
        r.insert(&c, "m", "assign = ;"),
        Err(RewriteError::InvalidText(_))
    ));
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module m (input logic a, output logic y);
    assign y = a;
    logic t;
    always_comb begin
      t = a;
    end
endmodule
module e;
  wire w;
endmodule
"
    );
}

#[test]
fn overlapping_edits_are_refused() {
    let (_d, c) = compile(
        "overlap",
        &[("m.sv", "module m (input logic a, b);\nendmodule\n")],
    )
    .unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "a", "x").unwrap();
    assert!(matches!(
        r.remove_port(&c, "m", "a"),
        Err(RewriteError::Overlap(_))
    ));
    assert_eq!(
        only(r, &c).unwrap(),
        "module m (input logic x, b);\nendmodule\n"
    );
}

#[test]
fn rename_follows_hierarchical_references() {
    let src = "\
module leaf (input logic clk);
  logic busy;
  initial $display(\"%0d\", top.busy);
endmodule
module top (input logic clk);
  typedef struct packed { logic busy; } s_t;
  s_t s;
  logic busy;
  leaf u (.clk);
  for (genvar i = 0; i < 2; i++) begin : g
    leaf v (.clk);
  end
  assign s.busy = u.busy | g[1].v.busy;
  check: assert property (@(posedge clk) u.busy |-> s.busy);
endmodule
";
    let (_d, c) = compile("hier", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "leaf", "busy", "active").unwrap();
    r.rename(&c, "top", "busy", "running").unwrap();
    assert_eq!(
        only(r, &c).unwrap(),
        "\
module leaf (input logic clk);
  logic active;
  initial $display(\"%0d\", top.running);
endmodule
module top (input logic clk);
  typedef struct packed { logic busy; } s_t;
  s_t s;
  logic running;
  leaf u (.clk);
  for (genvar i = 0; i < 2; i++) begin : g
    leaf v (.clk);
  end
  assign s.busy = u.active | g[1].v.active;
  check: assert property (@(posedge clk) u.active |-> s.busy);
endmodule
"
    );
}

/// Every edit that adds or removes lines, on an ANSI and a non-ANSI module.
fn edit_lines(test: &str, src: &str) -> Result<String, Box<dyn std::error::Error>> {
    let (_dir, c) = compile(test, &[("t.sv", src)])?;
    let mut r = Rewriter::new();
    for m in ["ansi", "classic", "bare"] {
        r.add_port(&c, m, Direction::In, "logic [1:0]", "extra")?;
        r.insert(&c, m, "logic t;\n\nassign t = 1'b0;")?;
    }
    r.remove_port(&c, "ansi", "b")?;
    r.remove_port(&c, "classic", "b")?;
    r.rename(&c, "ansi", "a", "din")?;
    Ok(only(r, &c)?)
}

#[test]
fn edits_use_the_line_ending_of_the_file() {
    let src = "\
module ansi (
  input  logic a, // data
  input  logic b,
  output logic y
);
  assign y = a;
endmodule
module classic (a, b, y);
  input a; // data
  input b;
  output y;
  assign y = a;
endmodule
module bare; endmodule
";
    let lf = edit_lines("lf", src).unwrap();
    assert!(!lf.contains('\r'));
    let crlf = edit_lines("crlf", &src.replace('\n', "\r\n")).unwrap();
    assert_eq!(crlf, lf.replace('\n', "\r\n"));
}

#[test]
fn a_file_that_is_not_utf8_is_refused() {
    let latin: &[u8] =
        b"module m (input logic a, output logic y);\n  // \xb5m\n  assign y = a;\nendmodule\n";
    let other: &[u8] =
        b"module top (input logic a, output logic y);\n  m u (.a(a), .y(y));\nendmodule\n";
    let (dir, c) = compile("latin", &[("latin.sv", latin), ("top.sv", other)]).unwrap();
    assert!(c.diagnostics.is_empty());
    let mut r = Rewriter::new();
    r.rename(&c, "m", "y", "z").unwrap();
    let refused = r.finish(&c);
    assert!(
        matches!(&refused, Err(RewriteError::NotUtf8(p)) if p.ends_with("latin.sv")),
        "{refused:?}"
    );
    let mut r = Rewriter::new();
    r.rename(&c, "top", "y", "z").unwrap();
    let text = only(r, &c).unwrap();
    assert!(text.contains("output logic z") && text.contains(".y(z)"));
    drop(dir);
}

#[test]
fn a_byte_order_mark_and_line_endings_stay() {
    let src =
        "\u{FEFF}module m (input logic a, output logic y);\r\n  assign y = a;\r\nendmodule\r\n";
    let (_dir, c) = compile("mark", &[("m.sv", src)]).unwrap();
    assert!(c.diagnostics.is_empty(), "{:?}", c.diagnostics);
    let mut r = Rewriter::new();
    r.rename(&c, "m", "y", "z").unwrap();
    let expected = src
        .replace("logic y", "logic z")
        .replace("assign y", "assign z");
    assert_eq!(only(r, &c).unwrap(), expected);
}

/// Renames `old` of `module` to `n` in `src`.
#[allow(clippy::unwrap_used)] // only tests call it
fn renamed(src: &str, module: &str, old: &str) -> Result<String, RewriteError> {
    let mut sources = Sources::default();
    sources.texts.push(("t.sv".into(), src.into()));
    let c = verilox::compile(&sources).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, module, old, "n")?;
    only(r, &c)
}

#[test]
fn rename_changes_every_use_of_the_name() {
    let leaf = "module leaf(input a, output y); assign y = a; endmodule\n";
    let ifc = "interface ifc; logic s; modport mp(input s); endinterface\n";
    for (module, old, src, new) in [
        (
            "top",
            "a",
            format!("{leaf}module top(input a, output y); leaf u(.*); endmodule\n"),
            format!("{leaf}module top(input n, output y); leaf u(.a(n), .*); endmodule\n"),
        ),
        (
            "top",
            "a",
            "module top(input a, output y); logic q[2]; assign q = '{default: a}; assign y = q[1]; endmodule\n".into(),
            "module top(input n, output y); logic q[2]; assign q = '{default: n}; assign y = q[1]; endmodule\n".into(),
        ),
        (
            "top",
            "I",
            "module top(input a, output y); localparam I = 1; logic q[2]; assign q = '{I: a, default: 0}; assign y = q[1]; endmodule\n".into(),
            "module top(input a, output y); localparam n = 1; logic q[2]; assign q = '{n: a, default: 0}; assign y = q[1]; endmodule\n".into(),
        ),
        (
            "ifc",
            "s",
            format!("{ifc}module c(ifc b, ifc.mp d, output y); assign y = b.s ^ d.s; endmodule\n"),
            format!("{}module c(ifc b, ifc.mp d, output y); assign y = b.n ^ d.n; endmodule\n", ifc.replace("logic s", "logic n").replace("input s", "input n")),
        ),
        (
            "ifc",
            "mp",
            format!("{ifc}module c(ifc.mp d, output y); assign y = d.s; endmodule\n"),
            format!("{}module c(ifc.n d, output y); assign y = d.s; endmodule\n", ifc.replace("mp", "n")),
        ),
        (
            "s",
            "a+b",
            "module s(input \\a+b , output y); assign y = \\a+b ; endmodule\nmodule top(input \\a+b , output y); s u(.\\a+b , .y); endmodule\n".into(),
            "module s(input n , output y); assign y = n ; endmodule\nmodule top(input \\a+b , output y); s u(.n(\\a+b ) , .y); endmodule\n".into(),
        ),
        (
            "top",
            "a",
            "module top(input a, output y); (* a = a *) wire w = a; assign y = w; specify (a => y) = 1; endspecify endmodule\n".into(),
            "module top(input n, output y); (* a = n *) wire w = n; assign y = w; specify (n => y) = 1; endspecify endmodule\n".into(),
        ),
        (
            "q",
            "v",
            "module q; logic v; endmodule\nmodule top(output y); struct packed { logic v; } q; assign q = 0; assign y = q.v; endmodule\n".into(),
            "module q; logic n; endmodule\nmodule top(output y); struct packed { logic v; } q; assign q = 0; assign y = q.v; endmodule\n".into(),
        ),
    ] {
        assert_eq!(renamed(&src, module, old).unwrap(), new);
    }
}

#[test]
fn rename_refuses_what_it_cannot_follow() {
    let leaf = "module leaf(input a, n = 1, output y); assign y = a; endmodule\n";
    for (module, old, src) in [
        ("top", "a", format!("{leaf}module top(input a, output y); leaf u(.*); endmodule\n")),
        ("ifc", "s", "interface ifc; logic s; endinterface\nmodule c(interface b, output y); assign y = b.s; endmodule\n".into()),
        ("leaf", "k", "module leaf; logic k; endmodule\nmodule s(output y); assign y = u.k; endmodule\nmodule top(output y); leaf u(); s v(y); endmodule\n".into()),
        ("top", "u", "module leaf; logic k; endmodule\nmodule s(output y); assign y = u.k; endmodule\nmodule top(output y); leaf u(); s v(y); endmodule\n".into()),
        ("top", "B", "module top(output logic [1:0] y); enum logic [1:0] {A, B[2]} e; assign e = B1; assign y = e; endmodule\n".into()),
        ("top", "a", "module mon(input x); endmodule\nmodule top(input a, output y); assign y = a; endmodule\nbind top mon m(.x(a));\n".into()),
        ("s", "a", "`define C(p) .p(p)\nmodule s(input a, output y); assign y = ~a; endmodule\nmodule top(input a, output y); s u(`C(a), `C(y)); endmodule\n".into()),
        ("top", "st", "`define FF(q) always_ff @(posedge clk) q <= q``_d;\nmodule top(input clk, st_d, output logic st); `FF(st) endmodule\n".into()),
        ("top", "t", "module top(input a, output y); typedef logic t; struct packed { t t; } s; assign s = '{t: a}; assign y = s.t; endmodule\n".into()),
    ] {
        let r = renamed(&src, module, old);
        assert!(r.is_err(), "{src}{r:?}");
    }
}

#[test]
fn an_included_declaration_of_two_modules_is_refused() {
    let src = "module a(output y); `include \"p.svh\"\nassign y = W; endmodule\nmodule b(output y); `include \"p.svh\"\nassign y = W; endmodule\n";
    let (_d, c) = compile("shared", &[("p.svh", "localparam W = 1;\n"), ("m.sv", src)]).unwrap();
    assert!(matches!(
        Rewriter::new().rename(&c, "a", "W", "V"),
        Err(RewriteError::Unsupported(_))
    ));
}

#[test]
fn a_new_name_is_checked_against_earlier_edits_and_uses() {
    let src =
        "localparam W = 4;\nmodule m(input a, b, output y); assign y = a ^ b ^ W; endmodule\n";
    let (_d, c) = compile("names", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.rename(&c, "m", "a", "x").unwrap();
    for e in [
        r.rename(&c, "m", "b", "x"),
        r.add_port(&c, "m", Direction::In, "", "x"),
    ] {
        assert!(
            matches!(e, Err(RewriteError::AlreadyDeclared { .. })),
            "{e:?}"
        );
    }
    let e = r.add_port(&c, "m", Direction::In, "", "W");
    assert!(matches!(e, Err(RewriteError::NameInUse { .. })), "{e:?}");
    r.add_port(&c, "m", Direction::In, "", "z").unwrap();
    assert!(r.rename(&c, "m", "b", "z").is_err());
}

#[test]
fn add_port_goes_right_after_the_last_port() {
    for (src, new) in [
        (
            "module m(a, y); input a; output y; assign y = a; endmodule\n",
            "module m(a, y, z); input a; output y;\n  input z; assign y = a; endmodule\n",
        ),
        (
            "module m(\n  input a,\n  output y /* one\n  two */\n);\nendmodule\n",
            "module m(\n  input a,\n  output y,\n  input z /* one\n  two */\n);\nendmodule\n",
        ),
        (
            "module m(input a, output \\y.o );\nendmodule\n",
            "module m(input a, output \\y.o , input z );\nendmodule\n",
        ),
    ] {
        let (_d, c) = compile("after", &[("m.sv", src)]).unwrap();
        let mut r = Rewriter::new();
        r.add_port(&c, "m", Direction::In, "", "z").unwrap();
        assert_eq!(only(r, &c).unwrap(), new);
    }
    let src = "module m(\n  input a, // data\n  output y // out\n);\nendmodule\n";
    let (_d, c) = compile("instead", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.add_port(&c, "m", Direction::In, "", "z").unwrap();
    r.remove_port(&c, "m", "y").unwrap();
    let new = "module m(\n  input a, // data\n  input z\n);\nendmodule\n";
    assert_eq!(only(r, &c).unwrap(), new);
}

#[test]
fn removed_ports_leave_the_others_as_they_were() {
    for (src, names, new) in [
        (
            "module m(output logic a, reg b, input c); endmodule\n",
            &["a"][..],
            "module m(output reg b, input c); endmodule\n",
        ),
        (
            "module m(input logic a, b, output logic y); endmodule\n",
            &["a", "b"],
            "module m(output logic y); endmodule\n",
        ),
        (
            "module m(input logic a, b, c, output y); endmodule\n",
            &["b", "a"],
            "module m(input logic c, output y); endmodule\n",
        ),
        (
            "module m(input a, b, output y); endmodule\n",
            &["b", "y"],
            "module m(input a); endmodule\n",
        ),
        (
            "module m(input a, output y); endmodule\n",
            &["a", "y"],
            "module m(); endmodule\n",
        ),
        (
            "module m(\n  input a, // one\n  // about b\n  input b\n);\nendmodule\n",
            &["a"],
            "module m(\n  // about b\n  input b\n);\nendmodule\n",
        ),
        (
            "module m(a, b, y); input a, b; output y; endmodule\nmodule t; m u(.a(), .b(), .y()); endmodule\n",
            &["b", "y"],
            "module m(a); input a;  endmodule\nmodule t; m u(.a()); endmodule\n",
        ),
    ] {
        let (_d, c) = compile("neighbours", &[("m.sv", src)]).unwrap();
        let mut r = Rewriter::new();
        for n in names {
            r.remove_port(&c, "m", n).unwrap();
        }
        assert_eq!(only(r, &c).unwrap(), new);
    }
    let (_d, c) = compile(
        "concat",
        &[(
            "m.sv",
            "module m({a, b}, .x(c)); input a, b, c; endmodule\n",
        )],
    )
    .unwrap();
    for n in ["a", "x"] {
        assert!(Rewriter::new().remove_port(&c, "m", n).is_err(), "{n}");
    }
}

#[test]
fn an_interface_port_after_a_removed_one_gets_no_direction() {
    let src = "interface ifc; logic x; endinterface\n\
               module c (input clk, ifc b, output y); assign y = b.x; endmodule\n";
    let (_d, c) = compile("remove-before-interface", &[("m.sv", src)]).unwrap();
    let mut r = Rewriter::new();
    r.remove_port(&c, "c", "clk").unwrap();
    assert_eq!(only(r, &c).unwrap(), src.replace("input clk, ", ""));
}

#[test]
fn words_of_a_macro_that_contain_a_renamed_argument_stay() {
    let src = "`define FF(q, d) always_ff @(posedge clk) q <= d;\n\
               module m (input clk, d, output logic q);\n  `FF(q, d)\nendmodule\n";
    let expected = src
        .replace("clk, d,", "clk, n,")
        .replace("`FF(q, d)\n", "`FF(q, n)\n");
    assert_eq!(renamed(src, "m", "d").unwrap(), expected);
}

#[test]
fn names_pasted_from_a_renamed_argument_are_refused() {
    let src = "`define FF(d) assign d``_q = d;\n\
               module m (input d, output d_q);\n  `FF(d)\nendmodule\n";
    let refused = renamed(src, "m", "d").unwrap_err();
    assert_eq!(refused, RewriteError::InMacro("FF".into()));
}

#[test]
fn rename_changes_the_resolution_function_of_a_nettype() {
    let src =
        "module m;\n  function automatic logic f(input logic d[]); return d[0]; endfunction\n  \
               nettype logic wide with f;\n  wide w;\nendmodule\n";
    let expected = src
        .replace("logic f(", "logic n(")
        .replace("with f", "with n");
    assert_eq!(renamed(src, "m", "f").unwrap(), expected);
}

/// The file `m.sv` after replacing each node of `kind` with the text `old`.
fn replaced(src: &str, kind: SyntaxKind, old: &str, new: &str) -> Result<String, RewriteError> {
    let name = format!("replace-{}", std::thread::current().name().unwrap_or("x"));
    let (_dir, c) = compile(&name.replace("::", "-"), &[("m.sv", src)])
        .map_err(|e| RewriteError::Unsupported(e.to_string()))?;
    let mut r = Rewriter::new();
    let mut found = 0;
    for unit in &c.library().units {
        for node in unit.root.descendants() {
            if node.kind() == kind && node_text(&node) == old {
                r.replace(&c, &node, new)?;
                found += 1;
            }
        }
    }
    assert!(found > 0, "{old}");
    only(r, &c)
}

#[test]
fn replace_groups_an_expression_only_where_it_has_to() {
    let line = |expr: &str| format!("module m;  assign y = {expr}; // y\nendmodule\n");
    for (src, new, want) in [
        ("a * 2", "b + c", "(b + c) * 2"),
        ("a * 2", "b * c", "b * c * 2"),
        ("2 - a", "b - c", "2 - (b - c)"),
        ("-a", "-b", "-(-b)"),
        ("f(a, 1)", "b + c", "f(b + c, 1)"),
        ("{a, b}", "b ? c : d", "{b ? c : d, b}"),
        ("a ? b : c", "b ? c : d", "(b ? c : d) ? b : c"),
        ("c ? b : a", "b ? c : d", "c ? b : b ? c : d"),
        ("a[3]", "b", "b[3]"),
        ("a", "b /* why */", "b /* why */"),
    ] {
        let out = replaced(&line(src), SyntaxKind::NameExpr, "a", new);
        assert_eq!(out, Ok(line(want)), "{src}");
    }
}

#[test]
fn replace_statements_items_and_types() {
    let src = "module m(input logic clk, a);
  logic [3:0] q;  // state
  (* keep *) wire w;
  wire v;
  always_ff @(posedge clk)
    if (a) q <= 1;  // one
    else   q <= 2;
endmodule
";
    let one = |kind, old, new| replaced(src, kind, old, new);
    let put = |old, new| Ok(src.replacen(old, new, 1));
    use SyntaxKind::*;
    assert_eq!(
        one(AssignStmt, "q <= 1;", "begin\n  q <= 3;\nend"),
        put("q <= 1;", "begin\n      q <= 3;\n    end")
    );
    let inner = one(AssignStmt, "q <= 1;", "if (q) q <= 3;");
    assert!(
        matches!(inner, Err(RewriteError::InvalidText(_))),
        "{inner:?}"
    );
    assert_eq!(
        one(AssignStmt, "q <= 2;", "if (q) q <= 3;"),
        put("q <= 2;", "if (q) q <= 3;")
    );
    assert_eq!(one(NetDecl, "wire v;", ""), put("  wire v;\n", ""));
    assert_eq!(
        one(NetDecl, "wire w;", ""),
        put("  (* keep *) wire w;\n", "")
    );
    assert_eq!(
        one(NetDecl, "wire v;", "wire v;\nwire u;  // new"),
        put("wire v;", "wire v;\n  wire u;  // new")
    );
    assert_eq!(
        one(DataType, "logic [3:0]", "logic [7:0]"),
        put("[3:0]", "[7:0]")
    );
    for (kind, old, new) in [
        (NetDecl, "wire v;", "endmodule module n;"),
        (NetDecl, "wire v;", "assign = 1;"),
        (AssignStmt, "q <= 2;", ""),
        (AssignStmt, "q <= 2;", "q <= 1; q <= 2;"),
        (AssignStmt, "q <= 2;", "q <= 1"),
        (LiteralExpr, "2", "1; q <= 2"),
        (LiteralExpr, "2", "1, 2"),
        (LiteralExpr, "2", ""),
        (DataType, "logic [3:0]", "logic a; logic"),
        (NameExpr, "q", "q + 1"),
    ] {
        let out = one(kind, old, new);
        assert!(
            matches!(out, Err(RewriteError::InvalidText(_))),
            "{new}: {out:?}"
        );
    }
    let bare = "module m; wire a, b; if (1) assign a = b; else assign b = a; endmodule\n";
    for new in ["", "wire c; wire d;", "if (0) assign a = b;"] {
        let out = replaced(bare, ContinuousAssign, "assign a = b;", new);
        assert!(
            matches!(out, Err(RewriteError::InvalidText(_))),
            "{new}: {out:?}"
        );
    }
    let name = one(Name, "v", "u");
    assert!(
        matches!(name, Err(RewriteError::Unsupported(_))),
        "{name:?}"
    );
    let comment = one(LiteralExpr, "1", "3 // three");
    assert!(comment.is_err(), "{comment:?}");
}

#[test]
fn replace_declarations_in_blocks() {
    use SyntaxKind::*;
    let src = "module m(input logic clk, a, output logic [3:0] q);
  function automatic logic [3:0] f(input logic [3:0] x);
    logic [3:0] t;  // sum
    t = x + 1;
    return t;
  endfunction
  task k;
    input b;
    localparam int N = 2;
    q = b + N;
  endtask
  always_ff @(posedge clk) begin : blk
    (* keep *) logic [1:0] n;
    typedef logic [3:0] w_t;
    n = a;
    q <= f(n);
  end
endmodule
";
    let one = |kind, old, new| replaced(src, kind, old, new);
    let put = |old, new| Ok(src.replacen(old, new, 1));
    for (kind, old, new) in [
        (DataDecl, "logic [3:0] t;", "logic [4:0] t = 0;"),
        (DataDecl, "logic [1:0] n;", "logic [2:0] n;"),
        (ParamDecl, "localparam int N = 2;", "localparam N = 3;"),
        (PortDecl, "input b;", "input [1:0] b;"),
        (TypedefDecl, "typedef logic [3:0] w_t;", "int i;"),
    ] {
        assert_eq!(one(kind, old, new), put(old, new), "{old}");
    }
    assert_eq!(
        one(DataDecl, "logic [3:0] t;", "logic [3:0] t;\nlogic u;"),
        put("logic [3:0] t;", "logic [3:0] t;\n    logic u;")
    );
    assert_eq!(
        one(TypedefDecl, "typedef logic [3:0] w_t;", ""),
        put("    typedef logic [3:0] w_t;\n", "")
    );
    assert_eq!(
        one(DataDecl, "logic [1:0] n;", ""),
        put("    (* keep *) logic [1:0] n;\n", "")
    );
    for text in ["t = 1;", "logic t; t = 1;", "assign t = 1;", "logic t"] {
        let out = one(DataDecl, "logic [3:0] t;", text);
        assert!(
            matches!(out, Err(RewriteError::InvalidText(_))),
            "{text}: {out:?}"
        );
    }
}

#[test]
fn replace_near_macros_and_directives() {
    let src = "`define W 8
`define SET(x) x <= 1;
`define TWO wire b; wire c;
module m(input logic clk, input logic [`W-1:0] a);
  logic q;
  always_ff @(posedge clk) begin q <= a[`W-1]; end
  always_ff @(posedge clk) `SET(q)
  `TWO
  always_comb begin
`ifdef X
    q = 1;
`endif
    q = 0;
  end
endmodule
";
    use SyntaxKind::*;
    let block = "begin q <= a[ 8-1]; end";
    assert_eq!(
        replaced(src, SeqBlock, block, "q <= a[`W-2];"),
        Ok(src.replace("begin q <= a[`W-1]; end", "q <= a[`W-2];"))
    );
    let in_macro = |name: &str| Err(RewriteError::InMacro(name.to_string()));
    assert_eq!(
        replaced(src, AssignStmt, "q <= 1;", "q <= 0;"),
        in_macro("SET")
    );
    assert_eq!(
        replaced(src, NetDecl, "wire b;", "wire d;"),
        in_macro("TWO")
    );
    assert_eq!(replaced(src, BinaryExpr, "8-1", "7"), in_macro("W"));
    let across = replaced(src, SeqBlock, "begin q = 0; end", "q = 0;");
    assert!(
        matches!(across, Err(RewriteError::Unsupported(_))),
        "{across:?}"
    );
    let broken = replaced(src, SeqBlock, block, "q <= a[`W-;");
    assert!(
        matches!(broken, Err(RewriteError::BrokenSyntax { line: 6, .. })),
        "{broken:?}"
    );
    let two = replaced(src, SeqBlock, block, "`SET(q) `SET(q)");
    assert!(two.is_err(), "{two:?}");
}

#[test]
fn replace_with_other_edits() {
    let part = "wire a = 1;\n";
    let src = "module m(output y);\r\n  wire s = 1 + 2;\r\n  assign y = s;\r\nendmodule\r\n";
    let twice = "module n;\n`include \"part.svh\"\nendmodule\nmodule o;\n`include \"part.svh\"\nendmodule\n";
    let files = [("m.sv", src), ("n.sv", twice), ("part.svh", part)];
    let (_dir, c) = compile("replace-edits", &files).unwrap();
    let library = c.library();
    let node = |kind, text: &str| {
        let mut all = library.units.iter().flat_map(|u| u.root.descendants());
        all.find(|n| n.kind() == kind && node_text(n) == text)
            .unwrap()
    };
    let sum = node(SyntaxKind::BinaryExpr, "1 + 2");
    let mut r = Rewriter::new();
    r.replace(&c, &sum, "s0\n+ s0").unwrap();
    let one = node(SyntaxKind::LiteralExpr, "1");
    assert!(matches!(
        r.replace(&c, &one, "3"),
        Err(RewriteError::Overlap(_))
    ));
    r.insert(&c, "m", "wire s0 = 1;").unwrap();
    r.rename(&c, "m", "s", "t").unwrap();
    let order = |name: &str| Err(RewriteError::EditOrder(name.into()));
    assert_eq!(r.insert(&c, "m", "assign z = s;"), order("s"));
    assert_eq!(r.insert(&c, "n", "wire s;"), Ok(()));
    r.remove_port(&c, "m", "y").unwrap();
    let out = finish(r, &c).unwrap();
    assert_eq!(
        out[0].1,
        "module m();\r\n  wire t = s0\r\n  + s0;\r\n  assign y = t;\r\n  wire s0 = 1;\r\nendmodule\r\n"
    );
    let mut r = Rewriter::new();
    r.insert(&c, "m", "wire u = s;").unwrap();
    assert_eq!(r.rename(&c, "m", "s", "t"), order("s"));
    let shared = node(SyntaxKind::NetDecl, "wire a = 1;");
    assert!(matches!(
        r.replace(&c, &shared, ""),
        Err(RewriteError::Unsupported(_))
    ));
    let (_other_dir, other) = compile("replace-other", &files).unwrap();
    assert!(matches!(
        r.replace(&other, &sum, "3"),
        Err(RewriteError::Unsupported(_))
    ));
}
