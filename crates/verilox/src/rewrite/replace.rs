// SPDX-License-Identifier: Apache-2.0
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use verilox_diag::Severity;
use verilox_hir::internal as ast;
use verilox_hir::internal::{Index, Input, Table};
use verilox_span::internal::on_large_stack;
use verilox_span::{FileId, SourceDb, Span};
use verilox_syntax::internal::{lex, TextRange};
use verilox_syntax::{KeywordVersion, Options, ParseOptions, SyntaxKind, SyntaxNode, SyntaxToken};

use super::{
    first_significant, indent_at, last_significant, line_start, path_of, plain, starts_line,
    unsupported, Edit, Opened, RewriteError, Rewriter,
};
use crate::Compiled;

/// What a node can be replaced by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Expr,
    Stmt,
    Items,
    /// Declarations in a block, function or task.
    Decls,
    Type,
}

/// A new text that has to be one node, or some items, in the edited file.
#[derive(Clone, Debug)]
pub(super) struct Replacement {
    pub edit: Edit,
    group: Group,
    /// The part of the text without comments around it.
    lead: usize,
    end: usize,
}

/// An edited file.
pub(super) struct Changed {
    pub file: FileId,
    pub text: String,
    /// Where each edit starts in the new text, by its place in the old one.
    pub starts: HashMap<(usize, usize), usize>,
}

/// The names in a text, and whether each follows a dot.
pub(super) type Names = HashSet<(String, bool)>;

fn holds_items(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(
        kind,
        ModuleDecl | InterfaceDecl | PackageDecl | GenerateBlock | GenerateRegion
    )
}

fn is_item(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    !matches!(
        kind,
        Name | EndLabel
            | Attribute
            | ParamPortList
            | PortList
            | NonAnsiPortList
            | ImportItem
            | Error
    )
}

fn holds_decls(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(kind, SeqBlock | ParBlock | FunctionDecl | TaskDecl)
}

fn is_decl(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(
        kind,
        DataDecl | ParamDecl | TypedefDecl | ImportDecl | PortDecl
    )
}

fn is_stmt(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::SeqBlock | SyntaxKind::ParBlock) || kind.name().ends_with("Stmt")
}

fn group_of(node: &SyntaxNode) -> Result<Group, RewriteError> {
    let kind = node.kind();
    let parent = node.parent().map(|p| p.kind());
    match kind {
        _ if ast::is_expr(kind) => Ok(Group::Expr),
        _ if is_stmt(kind) => Ok(Group::Stmt),
        SyntaxKind::DataType => Ok(Group::Type),
        _ if parent.is_some_and(holds_items) && is_item(kind) => Ok(Group::Items),
        _ if parent.is_some_and(holds_decls) && is_decl(kind) => Ok(Group::Decls),
        _ => Err(unsupported(&format!("replacing a {}", kind.name()))),
    }
}

/// The names in `text`, with the range of what is no comment or space.
fn read(text: &str, keywords: KeywordVersion) -> (Names, usize, usize) {
    let file = SourceDb::new().add("rewrite.sv", text);
    let mut names = Names::new();
    let (mut lead, mut end, mut dot) = (None, 0, false);
    for t in lex(text, file, keywords).tokens {
        if t.kind.is_trivia() {
            continue;
        }
        let word = &text[t.span.range()];
        if matches!(t.kind, SyntaxKind::Ident | SyntaxKind::EscapedIdent) {
            names.insert((word.trim_start_matches('\\').to_string(), dot));
        }
        dot = t.kind == SyntaxKind::Dot;
        lead.get_or_insert(t.span.start as usize);
        end = t.span.end as usize;
    }
    (names, lead.unwrap_or(0), end)
}

/// Whether the text in `span` is what `group` asks for: one node, or items
/// that are directly in the same construct.
fn is_whole(table: &Table, span: Span, group: Group) -> bool {
    let own =
        |t: &u32| table.token_span(*t).file == span.file && table.token_expansion(*t).is_none();
    let first = table
        .significant(0)
        .filter(own)
        .find(|&t| table.token_span(t).start == span.start);
    let last = table
        .significant(0)
        .filter(own)
        .find(|&t| table.token_span(t).end == span.end);
    let (Some(first), Some(last)) = (first, last) else {
        return false;
    };
    let above = |t: u32| std::iter::successors(table.parent(t), |&p| table.parent(p));
    let starts = |&n: &u32| table.significant(n).next() == Some(first);
    let ends = |&n: &u32| table.significant(n).next_back() == Some(last);
    let item = |&n: &u32| {
        let holder = table.parent(n).map(|p| table.kind(p));
        match group {
            Group::Decls => holder.is_some_and(holds_decls) && is_decl(table.kind(n)),
            _ => holder.is_some_and(holds_items) && is_item(table.kind(n)),
        }
    };
    let between = |a: u32, b: u32| {
        let within = |n: &u32| (a..=b).contains(n) && table.kind(*n).is_node();
        let mut all = table.parent(a).into_iter().flat_map(|p| table.children(p));
        group != Group::Decls || all.all(|n| !within(&n) || is_decl(table.kind(n)))
    };
    let mut nodes = above(first).take_while(starts);
    match group {
        Group::Items | Group::Decls => {
            let to: Vec<u32> = above(last).take_while(ends).filter(item).collect();
            nodes.any(|a| {
                item(&a)
                    && to
                        .iter()
                        .any(|&b| table.parent(a) == table.parent(b) && between(a, b))
            })
        }
        Group::Expr => nodes.any(|n| ast::is_expr(table.kind(n)) && ends(&n)),
        Group::Stmt => nodes.any(|n| is_stmt(table.kind(n)) && ends(&n)),
        Group::Type => nodes.any(|n| table.kind(n) == SyntaxKind::DataType && ends(&n)),
    }
}

/// Whether `text` between two others parses as what `group` asks for.
fn stands(before: &str, text: &str, after: &str, group: Group, keywords: KeywordVersion) -> bool {
    let (_, lead, end) = read(text, keywords);
    let mut db = SourceDb::new();
    let file = db.add("rewrite.sv", format!("{before}{text}{after}"));
    let mut options = Options::default();
    options.keyword_version = keywords;
    let pp = verilox_syntax::preprocess(&mut db, file, &options);
    let parse = verilox_syntax::parse(&db, &pp, &ParseOptions::default());
    if verilox_diag::has_errors(&pp.diagnostics) || verilox_diag::has_errors(&parse.diagnostics) {
        return false;
    }
    let input = Input {
        file,
        pp: &pp,
        parse: &parse,
        library: false,
    };
    let span = Span::new(file, before.len() + lead, before.len() + end);
    let tables = Index::new(&[input]).tables();
    tables.iter().any(|t| is_whole(t, span, group))
}

/// The text of `whole` before and after `node`, with macros expanded and one
/// space for what is between its tokens.
fn around(whole: &SyntaxNode, node: &SyntaxNode) -> (String, String) {
    let (mut before, mut after) = (String::new(), String::new());
    let range = node.text_range();
    let tokens = whole.descendants_with_tokens();
    for t in tokens.filter_map(|e| e.into_token()) {
        let at = t.text_range();
        let side = match () {
            _ if at.end() <= range.start() => &mut before,
            _ if at.start() >= range.end() => &mut after,
            _ => continue,
        };
        side.push_str(if t.kind().is_trivia() { " " } else { t.text() });
    }
    (before, after)
}

/// Whether `node` is the only item of a generate block without `begin`.
fn is_bare(node: &SyntaxNode) -> bool {
    let block = node.parent();
    block.is_some_and(|b| {
        b.kind() == SyntaxKind::GenerateBlock && ast::token(&b, SyntaxKind::KwBegin).is_none()
    })
}

fn next_significant(tok: &SyntaxToken) -> Option<SyntaxToken> {
    std::iter::successors(tok.next_token(), |t| t.next_token()).find(|t| !t.kind().is_trivia())
}

/// `text` as it goes in place of `node`: an expression in parentheses where
/// the operators around it would take it apart.
fn fitted(
    node: &SyntaxNode,
    last: &SyntaxToken,
    group: Group,
    text: &str,
    keywords: KeywordVersion,
) -> Result<String, RewriteError> {
    let fits = |before: &str, text: &str, after: &str| {
        stands(
            &format!("module m; {before}"),
            text,
            &format!("{after} endmodule"),
            group,
            keywords,
        )
    };
    let next = next_significant(last).map(|t| t.kind());
    let before_else = next == Some(SyntaxKind::KwElse);
    // A comment may end the text.
    let fits_in = |text: &str| match group {
        Group::Expr => false,
        Group::Stmt if before_else => fits("initial if (x) ", text, "\n else ;"),
        Group::Stmt => fits("initial ", text, "\n"),
        Group::Type => fits("typedef ", text, " t;") || fits("wire ", text, " t;"),
        Group::Decls => match node.parent().map(|p| p.kind()) {
            Some(SyntaxKind::FunctionDecl) => fits("function f; ", text, "\n endfunction"),
            Some(SyntaxKind::TaskDecl) => fits("task t; ", text, "\n endtask"),
            _ => fits("initial begin ", text, "\n end"),
        },
        Group::Items => {
            let stands = |a: &str, b: &str| stands(a, text, b, group, keywords);
            match node.parent().map(|p| p.kind()) {
                Some(SyntaxKind::InterfaceDecl) => stands("interface m; ", "\n endinterface"),
                Some(SyntaxKind::PackageDecl) => stands("package m; ", "\n endpackage"),
                Some(SyntaxKind::GenerateBlock) if is_bare(node) && before_else => {
                    fits("if (1) ", text, "\n else ;")
                }
                Some(SyntaxKind::GenerateBlock) if is_bare(node) => fits("if (1) ", text, "\n"),
                Some(SyntaxKind::GenerateBlock) => fits("if (1) begin ", text, "\n end"),
                Some(SyntaxKind::GenerateRegion) => fits("generate ", text, "\n endgenerate"),
                _ => fits("", text, "\n"),
            }
        }
    };
    let old = verilox_syntax::node_text(node);
    // Not every place is one for these checks. Those of the result follow.
    let ok = match group {
        Group::Expr => {
            let whole = node.ancestors().take_while(|n| ast::is_expr(n.kind()));
            let whole = whole.last().unwrap_or_else(|| node.clone());
            // What is assigned or called is no expression like others.
            let (holder, a, b) = match whole.parent().map(|p| (p.kind(), p)) {
                Some((SyntaxKind::AssignStmt | SyntaxKind::ExprStmt, p)) => (p, "initial ", ""),
                Some((SyntaxKind::DelayControl, p)) => (p, "initial ", " ;"),
                Some((SyntaxKind::AssignItem, p)) => (p, "assign ", ";"),
                _ => (whole, "assign x = ", ";"),
            };
            let (before, after) = around(&holder, node);
            let fits = |text: &str| fits(&format!("{a}{before}"), text, &format!("{after}{b}"));
            let grouped = format!("({text})");
            let parent = node.parent().map(|p| p.kind());
            let inside = parent.is_some_and(|k| ast::is_expr(k) || k == SyntaxKind::DelayControl);
            if inside && !fits(text) && fits(&grouped) {
                return Ok(grouped);
            }
            fits(text) || !fits(&old)
        }
        _ => fits_in(text) || !fits_in(&old),
    };
    match ok {
        true => Ok(text.to_string()),
        false => Err(RewriteError::InvalidText(text.into())),
    }
}

/// The source text from `first` to `last`. The uses of macros between them
/// go with it.
fn extent(c: &Opened, first: &SyntaxToken, last: &SyntaxToken) -> Result<Span, RewriteError> {
    let (from, to) = (plain(c, first)?, plain(c, last)?);
    let across = || unsupported("an edit across an included file");
    if from.file != to.file {
        return Err(across());
    }
    let span = Span {
        end: to.end,
        ..from
    };
    let within = |s: Span| s.file == span.file && span.start <= s.start && s.end <= span.end;
    let mut tok = first.clone();
    while tok != *last {
        match (c.library.token_expansion(&tok), tok.kind()) {
            (Some(e), _) if within(e.use_span) => {}
            (Some(e), _) => return Err(RewriteError::InMacro(e.name.clone())),
            (None, SyntaxKind::DirectiveTrivia | SyntaxKind::InactiveTrivia) => {
                return Err(unsupported("an edit across a compiler directive"));
            }
            (None, _) if c.library.token_span(&tok).is_some_and(within) => {}
            (None, _) => return Err(across()),
        }
        tok = tok.next_token().ok_or_else(across)?;
    }
    Ok(span)
}

/// The files that are part of the design more than once.
fn read_twice(tables: &[Table]) -> HashSet<FileId> {
    let mut last: HashMap<FileId, (usize, u32)> = HashMap::new();
    let mut twice = HashSet::new();
    for (i, table) in tables.iter().enumerate() {
        for t in table.significant(0) {
            if table.token_expansion(t).is_some() {
                continue;
            }
            let span = table.token_span(t);
            if let Some((other, start)) = last.insert(span.file, (i, span.start)) {
                if other != i || span.start <= start {
                    twice.insert(span.file);
                }
            }
        }
    }
    twice
}

/// A node by where it is: the position of its file in the library, its kind
/// and its text range in the tree.
pub(super) type Place = (usize, SyntaxKind, TextRange);

fn find(c: &Opened, (unit, kind, range): Place) -> Option<SyntaxNode> {
    let root = c.library.units.get(unit)?.root.clone();
    let down = |n: &SyntaxNode| n.child_or_token_at_range(range)?.into_node();
    std::iter::successors(Some(root), down).find(|n| n.kind() == kind && n.text_range() == range)
}

impl Rewriter {
    /// Replaces an expression, a statement, a data type, an item of a module,
    /// interface, package or generate block, or a declaration in a block,
    /// function or task. `node` is from [`Compiled::library`]. The text is one
    /// of the same sort; several items or declarations can take the place of
    /// one, and an empty text removes it. An expression
    /// gets parentheses where the operators around it need them. Names in the
    /// text are not checked: compile the result to find those that are not
    /// declared.
    pub fn replace(
        &mut self,
        c: &Compiled,
        node: &SyntaxNode,
        text: &str,
    ) -> Result<(), RewriteError> {
        let root = node.ancestors().last();
        let library = c.library();
        let unit = library
            .units
            .iter()
            .position(|u| Some(&u.root) == root.as_ref());
        let unit = unit.ok_or_else(|| unsupported("a node of another design"))?;
        self.replace_at(c, (unit, node.kind(), node.text_range()), text)
    }

    /// [`Rewriter::replace`] for a node by its place.
    #[doc(hidden)]
    pub fn replace_at(
        &mut self,
        c: &Compiled,
        place: (usize, SyntaxKind, TextRange),
        text: &str,
    ) -> Result<(), RewriteError> {
        let twice = self
            .twice
            .get_or_insert_with(|| Arc::new(read_twice(&c.syntax_tables())))
            .clone();
        let text = text.trim();
        let keywords = c.sources.keywords;
        let (names, module, new) = on_large_stack(|| {
            let c = &Opened::new(c);
            let node = find(c, place).ok_or_else(|| unsupported("a node of another design"))?;
            let new = replacement(c, &node, text, keywords)?;
            if twice.contains(&new.edit.file) {
                return Err(unsupported("an edit of a file that is included twice"));
            }
            let edits = std::slice::from_ref(&new.edit);
            self.check_overlap(c, edits)?;
            if self.removals(c)?.iter().any(|o| o.overlaps(&new.edit)) {
                return Err(RewriteError::Overlap(path_of(c.db, new.edit.file)));
            }
            let holder = node.ancestors().find(|n| {
                use SyntaxKind::*;
                matches!(n.kind(), ModuleDecl | InterfaceDecl | PackageDecl)
            });
            let module = holder.and_then(|m| ast::name_of(&m)).unwrap_or_default();
            Ok((read(text, keywords).0, module, new))
        })?;
        self.check_names(&module, &names)?;
        self.texts.push((module, names));
        self.edits.push(new.edit.clone());
        self.replaced.push(new);
        Ok(())
    }

    /// Refuses a text with a name that an earlier edit has renamed.
    pub(super) fn check_names(&self, module: &str, names: &Names) -> Result<(), RewriteError> {
        let stale = self
            .renamed
            .iter()
            .find(|(m, old, _)| uses(module, names, m, old));
        match stale {
            Some((_, old, _)) => Err(RewriteError::EditOrder(old.clone())),
            None => Ok(()),
        }
    }

    pub(super) fn text_names(c: &Compiled, text: &str) -> Names {
        read(text, c.sources.keywords).0
    }

    /// Reads the design again with the new files.
    pub(super) fn check_result(
        &self,
        c: &Compiled,
        changed: &[Changed],
    ) -> Result<(), RewriteError> {
        let mut sources = c.sources.clone();
        for (id, f) in c.db.files() {
            let new = changed.iter().find(|n| n.file == id);
            let text = new.map_or(f.text(), |n| &n.text);
            match f.path() {
                Some(p) => {
                    let name = p.to_string_lossy().into_owned();
                    sources.texts.push((name, text.to_string()));
                }
                None if new.is_some() => {
                    let old = |t: &&mut (String, String)| t.0 == f.name() && t.1 == f.text();
                    if let Some(t) = sources.texts.iter_mut().find(old) {
                        t.1 = text.to_string();
                    }
                }
                None => {}
            }
        }
        let front = crate::read(&sources).map_err(|e| RewriteError::Unsupported(e.to_string()))?;
        let mut known: HashMap<(&str, &str), usize> = HashMap::new();
        for d in &c.diagnostics {
            *known.entry((d.code.as_str(), &d.message)).or_default() += 1;
        }
        for d in front.diagnostics() {
            if d.severity() != Severity::Error {
                continue;
            }
            match known.get_mut(&(d.code.as_str(), d.message.as_str())) {
                Some(n) if *n > 0 => *n -= 1,
                _ => {
                    return Err(RewriteError::BrokenSyntax {
                        path: path_of(&front.db, d.span.file),
                        line: front.db.location(d.span).pos.line,
                        message: d.message.clone(),
                    })
                }
            }
        }
        let tables = front.index().tables();
        for r in self.replaced.iter().filter(|r| !r.edit.text.is_empty()) {
            let (old, e) = (c.db.file(r.edit.file), &r.edit);
            let same = |f: &verilox_span::SourceFile| match old.path() {
                Some(p) => f.path() == Some(p),
                None => f.path().is_none() && f.name() == old.name(),
            };
            let changed = changed.iter().find(|n| n.file == e.file);
            let start = changed.and_then(|n| n.starts.get(&(e.start, e.end)));
            let crlf = ends_with_crlf(old.text());
            let len = |t: &str| super::with_line_ends(t, crlf).len();
            let whole = start.is_some_and(|start| {
                let (a, b) = (
                    start + len(&e.text[..r.lead]),
                    start + len(&e.text[..r.end]),
                );
                let files = front.db.files().filter(|(_, f)| same(f));
                files.into_iter().any(|(id, _)| {
                    let span = Span::new(id, a, b);
                    tables.iter().any(|t| is_whole(t, span, r.group))
                })
            });
            if !whole {
                return Err(RewriteError::InvalidText(e.text.clone()));
            }
        }
        Ok(())
    }
}

pub(super) fn ends_with_crlf(src: &str) -> bool {
    src.find('\n').is_some_and(|i| src[..i].ends_with('\r'))
}

/// Whether a text in `module` can mean the name `old` that `of` declares.
pub(super) fn uses(module: &str, names: &Names, of: &str, old: &str) -> bool {
    let has = |dot| names.contains(&(old.to_string(), dot));
    has(true) || (module == of && has(false))
}

fn replacement(
    c: &Opened,
    node: &SyntaxNode,
    text: &str,
    keywords: KeywordVersion,
) -> Result<Replacement, RewriteError> {
    let group = group_of(node)?;
    let empty = || unsupported("replacing a node without text");
    let mut first = first_significant(node).ok_or_else(empty)?;
    let last = last_significant(node).ok_or_else(empty)?;
    if text.is_empty() {
        if !matches!(group, Group::Items | Group::Decls) || is_bare(node) {
            return Err(RewriteError::InvalidText(String::new()));
        }
        // Its attributes would go to the next item.
        let before = std::iter::successors(node.prev_sibling(), |n| n.prev_sibling());
        let attributes = before.take_while(|n| n.kind() == SyntaxKind::Attribute);
        if let Some(t) = attributes.last().and_then(|a| first_significant(&a)) {
            first = t;
        }
    }
    let span = extent(c, &first, &last)?;
    let src = c.db.file(span.file).text();
    let (mut start, mut end) = (span.start as usize, span.end as usize);
    let rest = &src[end..src[end..].find('\n').map_or(src.len(), |i| end + i)];
    let mut new = String::new();
    if text.is_empty() {
        if rest.trim().is_empty() && starts_line(src, start) {
            start = line_start(src, start);
            end = (end + rest.len() + 1).min(src.len());
        }
    } else {
        let fitted = match text.contains('`') {
            true => text.to_string(),
            false => fitted(node, &last, group, text, keywords)?,
        };
        let (_, _, code) = read(&fitted, keywords);
        if fitted[code..].contains("//") && !rest.trim().is_empty() {
            return Err(unsupported("a comment before the rest of a line"));
        }
        let indent = indent_at(src, start);
        for (i, line) in fitted.lines().enumerate() {
            if i > 0 {
                new.push('\n');
                new.push_str(if line.trim().is_empty() { "" } else { indent });
            }
            new.push_str(line);
        }
    }
    let (_, lead, code) = read(&new, keywords);
    Ok(Replacement {
        edit: Edit {
            file: span.file,
            start,
            end,
            text: new,
        },
        group,
        lead,
        end: code,
    })
}
