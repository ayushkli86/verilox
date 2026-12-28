// SPDX-License-Identifier: Apache-2.0
//! `docs/syntax-kinds.md` lists every kind of syntax node with an example and
//! what the nodes in the fixtures hold. Regenerate with
//! `VERILOX_UPDATE_DOCS=1 cargo test -p verilox-testkit --test kinds_doc`.

#![allow(clippy::expect_used)] // every function here is test code

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;

use verilox::syntax::{node_text, SyntaxKind};
use verilox::{compile, Sources};
use verilox_testkit::{discover, workspace_root, Stage};

#[derive(Default)]
struct Seen {
    example: Option<String>,
    inside: BTreeSet<&'static str>,
}

/// Short, but with the parts that are typical for the kind.
fn better(new: &str, old: &str) -> bool {
    let key = |t: &str| (t.len().abs_diff(24), t.to_string());
    key(new) < key(old)
}

fn group(kind: SyntaxKind) -> &'static str {
    match kind.name() {
        n if n.ends_with("Stmt") || n.ends_with("Block") && n != "SpecifyBlock" => "statements",
        n if n.ends_with("Expr") => "expressions",
        n => n,
    }
}

fn collect() -> BTreeMap<SyntaxKind, Seen> {
    let mut seen: BTreeMap<SyntaxKind, Seen> = BTreeMap::new();
    for fx in Stage::ALL.iter().flat_map(|&s| discover(s).0) {
        let mut sources = Sources::default();
        sources.files = vec![fx.path.clone()];
        let c = compile(&sources).expect("a file that can be read");
        if c.has_errors() {
            continue;
        }
        for unit in &c.library().units {
            for node in unit.root.descendants() {
                let entry = seen.entry(node.kind()).or_default();
                entry
                    .inside
                    .extend(node.children().map(|n| group(n.kind())));
                if u32::from(node.text_range().len()) > 200 {
                    continue;
                }
                let text = node_text(&node);
                let old = entry.example.as_deref();
                if !text.is_empty() && old.is_none_or(|old| better(&text, old)) {
                    entry.example = Some(text);
                }
            }
        }
    }
    seen
}

fn generate() -> String {
    let mut out = String::from(
        "| Kind | Example | Nodes directly in it |\n\
         |---|---|---|\n",
    );
    let seen = collect();
    for kind in SyntaxKind::nodes().filter(|k| *k != SyntaxKind::Error) {
        let none = Seen::default();
        let s = seen.get(&kind).unwrap_or(&none);
        let example = match &s.example {
            Some(t) if t.len() <= 70 => format!("`{}`", t.replace('|', "\\|")),
            _ => String::new(),
        };
        let inside: Vec<&str> = s.inside.iter().copied().collect();
        let _ = writeln!(
            out,
            "| `{}` | {example} | {} |",
            kind.name(),
            inside.join(", ")
        );
    }
    out
}

#[test]
fn kinds_doc_is_current() {
    let path = workspace_root().join("docs/syntax-kinds.md");
    let text = generate();
    if std::env::var_os("VERILOX_UPDATE_DOCS").is_some() {
        fs::write(&path, &text).expect("a file that can be written");
        return;
    }
    assert!(
        fs::read_to_string(&path).unwrap_or_default() == text,
        "docs/syntax-kinds.md is stale; run VERILOX_UPDATE_DOCS=1 cargo test -p verilox-testkit --test kinds_doc"
    );
}
