// SPDX-License-Identifier: Apache-2.0
//! The syntax tree as a table is the same tree.

#![allow(clippy::expect_used)] // every function here is test code

use std::sync::atomic::{AtomicUsize, Ordering};

use verilox::hir::internal::{name_of, Table};
use verilox::hir::Library;
use verilox::syntax::{node_text, SyntaxElement};
use verilox::{compile, Compiled, Sources};
use verilox_testkit::{discover, Fixture, Stage};

fn compare(c: &Compiled, library: &Library, table: &Table, root: SyntaxElement) {
    let mut open: Vec<(u32, SyntaxElement)> = Vec::new();
    let mut count = 0;
    let elements = root.as_node().expect("a root").descendants_with_tokens();
    for (at, element) in (0..).zip(elements) {
        assert_eq!(table.kind(at), element.kind());
        let range = element.text_range();
        assert_eq!(table.range(at), (range.start().into(), range.end().into()));
        let parent = element.parent().map(SyntaxElement::from);
        while open.last().is_some_and(|(_, e)| Some(e) != parent.as_ref()) {
            assert_eq!(open.pop().map(|(o, _)| table.end(o)), Some(at));
        }
        assert_eq!(table.parent(at), open.last().map(|(o, _)| *o));
        match &element {
            SyntaxElement::Token(t) => {
                let span = table.token_span(at);
                assert_eq!(c.db.text(span), t.text());
                assert_eq!(Some(span), library.token_span(t));
                assert_eq!(table.token_expansion(at), library.token_expansion(t));
                assert_eq!(table.end(at), at + 1);
            }
            SyntaxElement::Node(n) => {
                assert_eq!(table.children(at).count(), n.children_with_tokens().count());
                if u32::from(n.text_range().len()) < 5000 {
                    assert_eq!(table.text(&c.db, at), node_text(n));
                }
                assert_eq!(table.name(&c.db, at).map(str::to_string), name_of(n));
                if let (Some(span), true) = (library.span(n), at > 0) {
                    assert_eq!(table.start_span(at), span);
                    assert!(table.end_span(at).start > 0);
                }
            }
        }
        open.push((at, element));
        count += 1;
    }
    assert_eq!((table.count(), table.end(0)), (count, count));
}

fn check(fx: &Fixture) {
    let mut sources = Sources::default();
    sources.files = vec![fx.path.clone()];
    sources.parameters = vec![("W".into(), "1".into())];
    let c = compile(&sources).expect("a file that can be read");
    let (library, tables) = (c.library(), c.syntax_tables());
    assert_eq!(tables.len() + 1, library.units.len());
    for (table, unit) in tables.iter().zip(&library.units) {
        compare(&c, &library, table, unit.root.clone().into());
    }
}

#[test]
fn a_table_is_the_tree() {
    let fixtures: Vec<Fixture> = Stage::ALL.iter().flat_map(|&s| discover(s).0).collect();
    assert!(fixtures.len() > 700);
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                while let Some(fx) = fixtures.get(next.fetch_add(1, Ordering::Relaxed)) {
                    check(fx);
                }
            });
        }
    });
}
