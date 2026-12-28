// SPDX-License-Identifier: Apache-2.0
//! Replaces the expressions, statements, types and items of every fixture and
//! compares the tree around them.

#![allow(clippy::expect_used)] // every function here is test code

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use verilox::rewrite::{RewriteError, Rewriter};
use verilox::syntax::{node_text, SyntaxKind, SyntaxNode};
use verilox::{compile, Compiled, Sources};
use verilox_testkit::{discover, Fixture, Stage};

/// The tree of the first file as text, with `#` for what is at `hole`.
fn shape(c: &Compiled, hole: (usize, usize)) -> String {
    let table = &c.syntax_tables()[0];
    let mut out = String::new();
    let mut open = vec![0];
    while let Some(at) = open.pop() {
        if !table.kind(at).is_node() {
            out.push_str(c.db.text(table.token_span(at)));
            out.push(' ');
            continue;
        }
        let first = table.significant(at).next();
        let last = table.significant(at).next_back();
        let from = first.map(|t| table.token_span(t).start as usize);
        let to = last.map(|t| table.token_span(t).end as usize);
        if (from, to) == (Some(hole.0), Some(hole.1)) {
            out.push('#');
            continue;
        }
        out.push_str(table.kind(at).name());
        out.push(' ');
        let children: Vec<u32> = table.children(at).collect();
        let kept = |t: &u32| table.kind(*t).is_node() || !table.kind(*t).is_trivia();
        open.extend(children.into_iter().filter(kept).rev());
    }
    out
}

fn compiled(name: &str, text: &str) -> Compiled {
    let mut sources = Sources::default();
    sources.texts = vec![(name.into(), text.into())];
    compile(&sources).expect("a text that can be read")
}

/// Fixtures in which each kind of node in each kind of parent is replaced.
const TRIES: usize = 3;

type Tried = Mutex<HashMap<(Option<SyntaxKind>, SyntaxKind), usize>>;

/// How many replacements were made and how many refused.
fn sweep(fx: &Fixture, tried: &Tried) -> (usize, usize) {
    let src = fx.source.replace("\r\n", "\n");
    let c = compiled("t.sv", &src);
    let library = c.library();
    if c.has_errors() || src.contains("`include") || src.contains("`line") || src.len() > 4000 {
        return (0, 0);
    }
    let (mut made, mut refused) = (0, 0);
    let mut seen = HashSet::new();
    for node in library.units[0].root.descendants() {
        let old = node_text(&node);
        let (Some(first), kind) = (library.span(&node), node.kind()) else {
            continue;
        };
        let place = (node.parent().map(|p| p.kind()), kind);
        let mut tried = tried.lock().expect("a test that has not failed");
        let count = tried.entry(place).or_insert(0);
        if !seen.insert(place) || *count == TRIES {
            continue;
        }
        *count += 1;
        drop(tried);
        let mut news = vec![old.clone()];
        if kind.name().ends_with("Expr") {
            let more = [
                "a0 + b0",
                "a0 ? b0 : c0",
                "-a0",
                "a0 <= b0",
                "a0 ** b0",
                "{a0, b0}",
            ];
            news.extend(more.map(String::from));
        }
        for new in news {
            let mut r = Rewriter::new();
            match r.replace(&c, &node, &new) {
                Ok(()) => {}
                Err(RewriteError::InvalidText(_)) if new == old => {
                    // Text of a macro parses in its own way.
                    assert!(src.contains('`'), "{}: {old}", fx.path.display());
                    continue;
                }
                Err(_) => {
                    refused += 1;
                    continue;
                }
            }
            let Ok(files) = r.finish(&c) else {
                assert!(new != old, "{}: {old}", fx.path.display());
                refused += 1;
                continue;
            };
            let text = &files[0].1;
            let start = first.start as usize;
            assert_eq!(text[..start], src[..start]);
            let old_end = end_of(&c, &node);
            let new_end = text.len() - (src.len() - old_end);
            let changed = compiled("t.sv", text);
            assert_eq!(
                shape(&changed, (start, new_end)),
                shape(&c, (start, old_end)),
                "{}: {old} -> {new}\n{text}",
                fx.path.display()
            );
            made += 1;
        }
    }
    (made, refused)
}

fn end_of(c: &Compiled, node: &SyntaxNode) -> usize {
    let library = c.library();
    let root = &library.units[0].root;
    assert!(node.ancestors().last().as_ref() == Some(root));
    let tokens = node.descendants_with_tokens();
    let last = tokens
        .filter_map(|e| e.into_token())
        .filter(|t| !t.kind().is_trivia())
        .last();
    let span = last.and_then(|t| library.token_span(&t));
    span.map_or(0, |s| s.end as usize)
}

#[test]
fn a_replaced_node_leaves_the_tree_around_it() {
    let fixtures: Vec<Fixture> = Stage::ALL.iter().flat_map(|&s| discover(s).0).collect();
    let (next, made, refused) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    let tried = Tried::default();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                while let Some(fx) = fixtures.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (m, r) = sweep(fx, &tried);
                    made.fetch_add(m, Ordering::Relaxed);
                    refused.fetch_add(r, Ordering::Relaxed);
                }
            });
        }
    });
    let (made, refused) = (made.into_inner(), refused.into_inner());
    assert!(made > 1000, "{made} made, {refused} refused");
}
