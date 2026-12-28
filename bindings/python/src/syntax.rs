// SPDX-License-Identifier: Apache-2.0
use std::hash::{Hash, Hasher};

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use verilox::hir::internal::Table;
use verilox::span::SourceDb;
use verilox::syntax::internal::TextRange;
use verilox::syntax::SyntaxKind;

use crate::{location, Design, Location};

/// Where a node or token is: the design, the file and the table entry.
struct Place {
    design: Py<Design>,
    file: usize,
    at: u32,
}

impl Place {
    fn table(&self) -> &Table {
        &self.design.get().syntax_tables()[self.file]
    }

    fn db(&self) -> &SourceDb {
        &self.design.get().c.db
    }

    fn kind(&self) -> SyntaxKind {
        self.table().kind(self.at)
    }

    fn to(&self, at: u32) -> Place {
        let design = Python::attach(|py| self.design.clone_ref(py));
        Place {
            design,
            at,
            ..*self
        }
    }

    fn parent(&self) -> Option<Node> {
        let at = self.table().parent(self.at)?;
        Some(Node(self.to(at)))
    }
}

impl PartialEq for Place {
    fn eq(&self, other: &Place) -> bool {
        let same = |p: &Place| (p.design.as_ptr(), p.file, p.at);
        same(self) == same(other)
    }
}

impl Hash for Place {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.design.as_ptr() as usize, self.file, self.at).hash(state);
    }
}

/// Where the Rust library finds a node.
pub fn place(node: &Node) -> (usize, SyntaxKind, TextRange) {
    let (start, end) = node.0.table().range(node.0.at);
    let range = TextRange::new(start.into(), end.into());
    (node.0.file, node.0.kind(), range)
}

pub fn is_of(node: &Node, design: &Py<Design>) -> bool {
    node.0.design.is(design)
}

/// The names of the kinds, which have to be those of nodes.
fn node_kinds(names: &[String]) -> PyResult<Vec<SyntaxKind>> {
    let kind = |name: &String| {
        let unknown = || PyValueError::new_err(format!("no node has the kind '{name}'"));
        let mut nodes = SyntaxKind::nodes();
        nodes.find(|k| k.name() == name).ok_or_else(unknown)
    };
    names.iter().map(kind).collect()
}

/// The root of the syntax tree of each file.
pub fn roots(design: &Bound<'_, Design>) -> Vec<Node> {
    let files = design.get().syntax_tables().len();
    let root = |file| {
        Node(Place {
            design: design.clone().unbind(),
            file,
            at: 0,
        })
    };
    (0..files).map(root).collect()
}

/// A construct in the source, such as a module or an expression, as it is
/// written: parameters keep their names and generate loops are not unrolled.
/// Macros are expanded, and text that `ifdef` leaves out has no nodes. `kind`
/// is the name of the construct. `text` has one space where the source has
/// spaces or comments. Two nodes are equal when they are the same place in the
/// same design.
#[pyclass(module = "verilox", frozen, eq, hash)]
#[derive(PartialEq, Hash)]
pub struct Node(Place);

#[pymethods]
impl Node {
    #[getter]
    fn kind(&self) -> &'static str {
        self.0.kind().name()
    }

    #[getter]
    fn text(&self) -> String {
        self.0.table().text(self.0.db(), self.0.at)
    }

    /// The name that the node declares or connects, such as that of a module,
    /// a signal, an instance or a port, without the backslash of an escaped
    /// one.
    #[getter]
    fn name(&self) -> Option<&str> {
        self.0.table().name(self.0.db(), self.0.at)
    }

    /// The first token, or for the root the start of the file.
    #[getter]
    fn location(&self) -> Location {
        location(self.0.db(), self.0.table().start_span(self.0.at))
    }

    /// The place after the last token.
    #[getter]
    fn end(&self) -> Location {
        location(self.0.db(), self.0.table().end_span(self.0.at))
    }

    /// The node around this one, or `None` for the root.
    #[getter]
    fn parent(&self) -> Option<Node> {
        self.0.parent()
    }

    /// The nodes directly in this one, in source order.
    #[getter]
    fn children(&self) -> Vec<Node> {
        let table = self.0.table();
        let children = table.children(self.0.at);
        children
            .filter(|&c| table.kind(c).is_node())
            .map(|c| Node(self.0.to(c)))
            .collect()
    }

    /// The first of `children` with a kind. Raises `ValueError` when there is
    /// no such kind.
    fn child(&self, kind: String) -> PyResult<Option<Node>> {
        let kind = node_kinds(&[kind])?[0];
        let table = self.0.table();
        let mut children = table.children(self.0.at);
        let found = children.find(|&c| table.kind(c) == kind);
        Ok(found.map(|c| Node(self.0.to(c))))
    }

    /// The node and all nodes below it in source order, or only those of the
    /// given kinds. Raises `ValueError` when there is no such kind.
    #[pyo3(signature = (*kinds))]
    fn walk(&self, kinds: Vec<String>) -> PyResult<Walk> {
        Ok(Walk {
            kinds: node_kinds(&kinds)?,
            end: self.0.table().end(self.0.at),
            next: self.0.to(self.0.at),
        })
    }

    /// The tokens of the node in source order. With `trivia` also the text
    /// between them: spaces, comments, directives, macro uses and what `ifdef`
    /// leaves out.
    #[pyo3(signature = (*, trivia=false))]
    fn tokens(&self, trivia: bool) -> Vec<Token> {
        let (table, at) = (self.0.table(), self.0.at);
        let token = |t| Token(self.0.to(t));
        match trivia {
            true => table.tokens(at).map(token).collect(),
            false => table.significant(at).map(token).collect(),
        }
    }

    fn __repr__(&self) -> String {
        let name = self.name().map(|n| format!(" {n}")).unwrap_or_default();
        format!("<Node {}{name} {}>", self.kind(), self.location().__str__())
    }
}

/// The nodes that `Node.walk` gives.
#[pyclass(module = "verilox")]
pub struct Walk {
    next: Place,
    end: u32,
    kinds: Vec<SyntaxKind>,
}

#[pymethods]
impl Walk {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> Option<Node> {
        let table = self.next.table();
        let wanted = |&i: &u32| {
            let kind = table.kind(i);
            kind.is_node() && (self.kinds.is_empty() || self.kinds.contains(&kind))
        };
        let found = (self.next.at..self.end).find(wanted);
        self.next.at = found.map_or(self.end, |i| i + 1);
        found.map(|i| Node(self.next.to(i)))
    }
}

/// A word, number, symbol or comment in the source. `parent` is the node it is
/// directly in. Of a token that a macro use stands for, `location` is where
/// its text is written, `macro` the name of the macro and `macro_location` the
/// place of the use. For a macro used in another one these are those of the
/// outer one.
#[pyclass(module = "verilox", frozen, eq, hash)]
#[derive(PartialEq, Hash)]
pub struct Token(Place);

#[pymethods]
impl Token {
    #[getter]
    fn kind(&self) -> &'static str {
        use SyntaxKind::*;
        match self.0.kind() {
            k if k.is_keyword() => "keyword",
            k if k.is_fixed() => "symbol",
            Ident | EscapedIdent => "identifier",
            SystemIdent => "system",
            IntLiteral | IntegerBase | BasedDigits | UnbasedUnsized | RealLiteral | TimeLiteral => {
                "number"
            }
            StringLiteral => "string",
            LineComment | BlockComment => "comment",
            Whitespace | Newline | LineContinuation => "space",
            Directive | DirectiveTrivia => "directive",
            InactiveTrivia => "inactive",
            MacroUsage | MacroUseTrivia => "macro",
            _ => "other",
        }
    }

    #[getter]
    fn text(&self) -> &str {
        let span = self.0.table().token_span(self.0.at);
        self.0.db().text(span)
    }

    #[getter]
    fn location(&self) -> Location {
        location(self.0.db(), self.0.table().token_span(self.0.at))
    }

    #[getter]
    fn parent(&self) -> Option<Node> {
        self.0.parent()
    }

    #[getter]
    fn r#macro(&self) -> Option<&str> {
        let expansion = self.0.table().token_expansion(self.0.at)?;
        Some(&expansion.name)
    }

    #[getter]
    fn macro_location(&self) -> Option<Location> {
        let expansion = self.0.table().token_expansion(self.0.at)?;
        Some(location(self.0.db(), expansion.use_span))
    }

    fn __repr__(&self) -> String {
        format!("<Token {} {:?}>", self.kind(), self.text())
    }
}
