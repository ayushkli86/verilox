// SPDX-License-Identifier: Apache-2.0
use std::sync::Arc;

use verilox_span::{FileId, SourceDb, Span};
use verilox_syntax::internal::{below, GreenNode};
use verilox_syntax::{Expansion, SyntaxKind};

use crate::ast::unescaped;
use crate::index::Tokens;

#[derive(Clone, Copy, Debug)]
struct Entry {
    kind: SyntaxKind,
    parent: u32,
    /// The entry after the last one below this.
    end: u32,
    /// How many tokens come before this.
    token: u32,
}

/// The syntax tree of a file as a list of its nodes and tokens, each before
/// what is below it. Entry 0 is the root. Threads can share it.
#[derive(Clone, Debug)]
pub struct Table {
    file: FileId,
    entries: Vec<Entry>,
    tokens: Arc<Tokens>,
}

impl Table {
    pub(crate) fn new(file: FileId, root: &GreenNode, tokens: Arc<Tokens>) -> Table {
        let mut entries = vec![Entry {
            kind: SyntaxKind::from_raw(root.kind().0),
            parent: 0,
            end: 0,
            token: 0,
        }];
        // Nodes with children left, and how many.
        let mut open = vec![(0u32, root.children().count())];
        let mut token = 0;
        for element in below(root) {
            close(&mut entries, &mut open);
            let at = entries.len() as u32;
            let parent = open.last_mut().map_or(0, |(parent, left)| {
                *left -= 1;
                *parent
            });
            let kind = SyntaxKind::from_raw(element.kind().0);
            entries.push(Entry {
                kind,
                parent,
                end: at + 1,
                token,
            });
            match element.as_node() {
                Some(node) => open.push((at, node.children().count())),
                None => token += 1,
            }
        }
        close(&mut entries, &mut open);
        Table {
            file,
            entries,
            tokens,
        }
    }

    /// Number of entries.
    pub fn count(&self) -> u32 {
        self.entries.len() as u32
    }

    /// Kind of a node or token.
    pub fn kind(&self, at: u32) -> SyntaxKind {
        self.entries[at as usize].kind
    }

    /// The node around a node or token.
    pub fn parent(&self, at: u32) -> Option<u32> {
        (at > 0).then(|| self.entries[at as usize].parent)
    }

    /// Where the text of a node or token starts and ends in the tree.
    pub fn range(&self, at: u32) -> (u32, u32) {
        let before = |i: u32| self.entries.get(i as usize).map(|e| e.token);
        let start = |i: u32| self.tokens.start(before(i));
        (start(at), start(self.end(at)))
    }

    /// The entry after the last one below `at`.
    pub fn end(&self, at: u32) -> u32 {
        self.entries[at as usize].end
    }

    /// Direct nodes and tokens of a node.
    pub fn children(&self, at: u32) -> impl Iterator<Item = u32> + '_ {
        let end = self.end(at);
        let first = Some(at + 1).filter(|&c| c < end);
        std::iter::successors(first, move |&c| Some(self.end(c)).filter(|&c| c < end))
    }

    /// All tokens at or below `at`.
    pub fn tokens(&self, at: u32) -> impl Iterator<Item = u32> + '_ {
        (at..self.end(at)).filter(|&i| !self.kind(i).is_node())
    }

    /// The tokens without comments, spaces and text that is not Verilog.
    pub fn significant(&self, at: u32) -> impl DoubleEndedIterator<Item = u32> + '_ {
        (at..self.end(at)).filter(|&i| {
            let kind = self.kind(i);
            !kind.is_node() && !kind.is_trivia() && kind != SyntaxKind::Unknown
        })
    }

    /// Where a token comes from.
    pub fn token_span(&self, token: u32) -> Span {
        let n = self.entries[token as usize].token;
        let known = self.tokens.span(n as usize);
        known.unwrap_or_else(|| Span::new(self.file, 0, 0))
    }

    /// The outermost macro expansion that a token comes from.
    pub fn token_expansion(&self, token: u32) -> Option<&Expansion> {
        self.tokens.expansion(self.entries[token as usize].token)
    }

    /// The start of the file for the root, the first token of other nodes,
    /// and for a node without tokens the place where they would be.
    pub fn start_span(&self, node: u32) -> Span {
        let start = Span::new(self.file, 0, 0);
        if node == 0 {
            return start;
        }
        if let Some(t) = self.significant(node).next() {
            return self.token_span(t);
        }
        let mut before = (0..node).rev();
        match before.find(|&i| !self.kind(i).is_node()) {
            Some(t) => after(self.token_span(t)),
            None => start,
        }
    }

    /// The place after the last token of a node.
    pub fn end_span(&self, node: u32) -> Span {
        match self.significant(node).next_back() {
            Some(t) => after(self.token_span(t)),
            None => self.start_span(node),
        }
    }

    /// The significant text of a node, with a space where the source has
    /// spaces or comments.
    pub fn text(&self, db: &SourceDb, node: u32) -> String {
        let mut out = String::new();
        let mut last = None;
        for t in self.significant(node) {
            let n = self.entries[t as usize].token;
            if last.is_some_and(|last| last + 1 != n) {
                out.push(' ');
            }
            last = Some(n);
            out.push_str(db.text(self.token_span(t)));
        }
        out
    }

    /// The text of the name directly in a node.
    pub fn name<'d>(&self, db: &'d SourceDb, node: u32) -> Option<&'d str> {
        let mut children = self.children(node);
        let name = children.find(|&c| self.kind(c) == SyntaxKind::Name)?;
        let is_name = |k: SyntaxKind| {
            k.is_keyword() || matches!(k, SyntaxKind::Ident | SyntaxKind::EscapedIdent)
        };
        let t = self.children(name).find(|&t| is_name(self.kind(t)))?;
        Some(unescaped((self.kind(t), db.text(self.token_span(t)))))
    }
}

fn after(span: Span) -> Span {
    Span {
        start: span.end,
        ..span
    }
}

/// Ends the innermost nodes that have no children left.
fn close(entries: &mut [Entry], open: &mut Vec<(u32, usize)>) {
    let end = entries.len() as u32;
    while let Some((node, _)) = open.pop_if(|(_, left)| *left == 0) {
        entries[node as usize].end = end;
    }
}
