// SPDX-License-Identifier: Apache-2.0
//! What a design is compiled from.

#![allow(clippy::unwrap_used)] // every function here is test code

use std::path::PathBuf;

use verilox::elab::Design;
use verilox::{Compiled, Sources};

const OLD: &str = "module leaf #(parameter int V = 1); endmodule\n";
const NEW: &str = "module leaf #(parameter int V = 2); endmodule\n";
const TOP: &str = "module top; leaf u (); endmodule\n";

struct Dir(PathBuf);

impl Dir {
    fn new(test: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("verilox-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn param(d: &Design, path: &str, name: &str) -> String {
    let inst = &d[d.find(path).unwrap()];
    let param = inst.params.iter().find(|p| p.name == name).unwrap();
    param.value.display()
}

fn codes(c: &Compiled) -> Vec<&str> {
    c.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

const TREE: &str = "package p; localparam int N = 6; endpackage
module leaf #(parameter int D = 1, parameter type T = logic); T t; endmodule
module top #(parameter int W = 4, parameter S = 0, parameter type T = logic) (output [W-1:0] y);
  T t;
  if (1) begin : g leaf u (); end
  leaf v [1:0] ();
endmodule
module other #(parameter int W = 5); endmodule
";

fn with_parameters(parameters: &[(&str, &str)], tops: &[&str]) -> Compiled {
    let mut sources = Sources::default();
    sources.texts = vec![("t.sv".into(), TREE.into())];
    sources.tops = tops.iter().map(|t| t.to_string()).collect();
    let given = parameters
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()));
    sources.parameters = given.collect();
    let expanded = verilox::compile(&sources).unwrap();
    sources.expand = false;
    let modules = verilox::compile(&sources).unwrap();
    assert_eq!(expanded.diagnostics, modules.diagnostics);
    let top = |c: &Compiled| c.design[c.design.tops[0]].params.clone();
    assert_eq!(top(&expanded), top(&modules));
    assert_eq!(modules.design[modules.design.tops[0]].path, tops[0]);
    expanded
}

#[test]
fn parameters_by_name_and_by_path() {
    let given = [
        ("W", "3"),
        ("W", "2 * p::N"),
        ("top.S", "\"ab\""),
        ("T", "logic [2:0]"),
        ("g.u.D", "7"),
        ("g.u.T", "p::N"),
        ("top.v[0].D", "8"),
    ];
    let c = with_parameters(&given[..5], &["top"]);
    assert_eq!(codes(&c), [""; 0]);
    let d = &c.design;
    assert_eq!(d[d.tops[0]].signal("y").unwrap().ty.width(), 12);
    assert_eq!(d[d.tops[0]].signal("t").unwrap().ty.width(), 3);
    assert_eq!(param(d, "top", "S"), "16'd24930");
    assert_eq!(param(d, "top.g.u", "D"), "7");
    let c = with_parameters(&given[6..], &["top"]);
    assert_eq!(param(&c.design, "top.v[0]", "D"), "8");
    assert_eq!(param(&c.design, "top.v[1]", "D"), "1");
}

#[test]
fn a_parameter_of_several_top_modules() {
    let c = with_parameters(
        &[("W", "9"), ("other.W", "10"), ("S", "1")],
        &["top", "other"],
    );
    assert_eq!(codes(&c), [""; 0]);
    assert_eq!(param(&c.design, "top", "W"), "9");
    assert_eq!(param(&c.design, "other", "W"), "10");
}

#[test]
fn parameters_that_nothing_has() {
    let given = [("Q", "1"), ("v[2].D", "1"), ("W", "nothing"), ("W", "")];
    let c = with_parameters(&given, &["top"]);
    let found: Vec<String> = c.diagnostics.iter().map(|d| d.render(&c.db)).collect();
    assert_eq!(
        found,
        [
            "<parameters>:5:6: error[E-UNDECLARED]: undeclared identifier 'nothing'",
            "<parameters>:6:1: error[E-EXPECTED-TOKEN]: expected a value for parameter 'W'",
            "<parameters>:3:1: error[E-PARAM-UNKNOWN]: no top module has a parameter 'Q'",
            "<parameters>:4:1: error[E-PARAM-UNKNOWN]: no top module has a parameter 'v[2].D'",
        ]
    );
}

#[test]
fn a_definition_replaces_an_earlier_one() {
    let dir = Dir::new("redefined");
    let mut sources = Sources::default();
    sources.files = vec![dir.file("a.sv", OLD), dir.file("b.sv", NEW)];
    sources.texts = vec![("top.sv".into(), TOP.into())];
    let c = verilox::compile(&sources).unwrap();
    assert_eq!(codes(&c), ["W-MODULE-REDEFINED"]);
    assert_eq!(param(&c.design, "top.u", "V"), "2");
}

#[test]
fn a_file_read_twice_defines_nothing_twice() {
    let dir = Dir::new("twice");
    let mut sources = Sources::default();
    let file = dir.file("a.sv", &format!("{OLD}{TOP}"));
    sources.files = vec![file.clone(), file];
    assert_eq!(codes(&verilox::compile(&sources).unwrap()), [""; 0]);
}

#[test]
fn a_source_replaces_a_library_module() {
    let dir = Dir::new("library");
    let mut sources = Sources::default();
    sources.files = vec![dir.file("a.sv", NEW)];
    sources.texts = vec![("top.sv".into(), TOP.into())];
    sources.libraries = vec![dir.file("cells.sv", OLD)];
    let c = verilox::compile(&sources).unwrap();
    assert_eq!(codes(&c), [""; 0]);
    assert_eq!(param(&c.design, "top.u", "V"), "2");
}

#[test]
fn a_text_replaces_the_file_of_its_name() {
    let dir = Dir::new("edit");
    let mut sources = Sources::default();
    sources.files = vec![dir.file("a.sv", &format!("{OLD}{TOP}"))];
    let c = verilox::compile(&sources).unwrap();
    let name = c.db.file(c.design[c.design.tops[0]].span.file).name();
    sources.texts = vec![(name.to_string(), format!("{NEW}{TOP}"))];
    let c = verilox::compile(&sources).unwrap();
    assert_eq!(codes(&c), [""; 0]);
    assert_eq!(param(&c.design, "top.u", "V"), "2");
}
