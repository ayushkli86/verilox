// SPDX-License-Identifier: Apache-2.0
//! Findings about conditions and operands that are written twice.

use std::collections::hash_map::{Entry, HashMap};

use verilox_diag::Code;
use verilox_hir::internal as ast;
use verilox_syntax::internal::GreenNodeData;
use verilox_syntax::{SyntaxKind, SyntaxNode, SyntaxToken};

use crate::elab::Elab;
use crate::ir::BinaryOp;
use crate::lint::{branches, shown};
use crate::lower::binary_op;
use crate::scope::{Env, Sym};

/// An expression or statement of a green tree as `may_repeat` sees it.
struct Part {
    kind: SyntaxKind,
    /// The operator of a binary expression.
    op: Option<SyntaxKind>,
    hash: u64,
    /// The hashes of what must not repeat in it: the operands of a chain of
    /// one operator, the conditions of a chain of `if` or the labels of a
    /// `case`.
    parts: Vec<u64>,
    /// How many expressions and statements it has so far.
    count: usize,
    /// Whether it is the inside of parentheses, which end later.
    inside: bool,
}

fn mix(hash: u64, word: u64) -> u64 {
    (hash.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95)
}

fn mix_text(hash: u64, text: &str) -> u64 {
    text.as_bytes().chunks(8).fold(hash, |hash, chunk| {
        let mut word = [0; 8];
        word[..chunk.len()].copy_from_slice(chunk);
        mix(hash, u64::from_le_bytes(word))
    })
}

fn has_twice(mut hashes: Vec<u64>) -> bool {
    hashes.sort_unstable();
    hashes.windows(2).any(|w| w[0] == w[1])
}

impl Part {
    fn new(node: &GreenNodeData) -> Part {
        let kind = SyntaxKind::from_raw(node.kind().0);
        let mut tokens = node.children().filter_map(|c| c.into_token());
        let mut first = || tokens.find_map(|t| significant(t.kind().0));
        Part {
            kind,
            op: (kind == SyntaxKind::BinaryExpr).then(&mut first).flatten(),
            hash: 0,
            parts: Vec::new(),
            count: 0,
            inside: false,
        }
    }

    /// Adds a part that ends; whether something repeats in it.
    fn add(&mut self, part: Part) -> bool {
        use SyntaxKind::*;
        let place = self.count;
        self.count += usize::from(part.kind != Attribute);
        if self.kind == ParenExpr {
            *self = Part {
                inside: true,
                ..part
            };
            return false;
        }
        self.hash = mix(self.hash, part.hash);
        let (is_part, continues) = match (self.kind, part.kind) {
            (BinaryExpr, BinaryExpr) => (true, self.op == part.op),
            (BinaryExpr, _) => (true, false),
            (IfStmt | ConditionalExpr, kind) => (place == 0, place == 2 && kind == self.kind),
            (CaseItem, kind) => (ast::is_expr(kind), false),
            (CaseStmt, CaseItem) => (false, true),
            _ => (false, false),
        };
        if continues {
            let (mut long, mut short) = (std::mem::take(&mut self.parts), part.parts);
            if long.len() < short.len() {
                std::mem::swap(&mut long, &mut short);
            }
            long.append(&mut short);
            self.parts = long;
            return false;
        }
        if is_part {
            self.parts.push(part.hash);
        }
        has_twice(part.parts)
    }
}

fn significant(raw: u16) -> Option<SyntaxKind> {
    let kind = SyntaxKind::from_raw(raw);
    (!kind.is_trivia()).then_some(kind)
}

/// Whether some operands or conditions of `item` could be the same, from
/// hashes of their text.
fn may_repeat(item: &GreenNodeData) -> bool {
    let mut open = vec![(Part::new(item), item.children())];
    while let Some((part, children)) = open.last_mut() {
        if let Some(child) = children.next() {
            if let Some(n) = child.into_node() {
                open.push((Part::new(n), n.children()));
            } else if let Some(t) = child.into_token() {
                let counts = part.kind != SyntaxKind::ParenExpr && !part.inside;
                if counts && significant(t.kind().0).is_some() {
                    part.hash = mix_text(part.hash, t.text());
                }
            }
            continue;
        }
        let Some((part, _)) = open.pop() else { break };
        let repeats = match open.last_mut() {
            Some((outer, _)) => outer.add(part),
            None => has_twice(part.parts),
        };
        if repeats {
            return true;
        }
    }
    false
}

/// All tokens of `e` but spaces and comments.
fn tokens(e: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> {
    let all = e.descendants_with_tokens().filter_map(|t| t.into_token());
    all.filter(|t| !t.kind().is_trivia())
}

pub(crate) fn without_parens(e: &SyntaxNode) -> SyntaxNode {
    let mut e = e.clone();
    while e.kind() == SyntaxKind::ParenExpr {
        match e.children().next() {
            Some(inner) => e = inner,
            None => break,
        }
    }
    e
}

/// The node that `e` is an operand or branch of.
fn user(e: &SyntaxNode) -> Option<SyntaxNode> {
    e.ancestors()
        .skip(1)
        .find(|p| p.kind() != SyntaxKind::ParenExpr)
}

/// The condition of an `if` or `?:`, and what is tested next when it is
/// false.
fn chain_link(e: &SyntaxNode) -> (Option<SyntaxNode>, Option<SyntaxNode>) {
    let next = match e.kind() {
        SyntaxKind::IfStmt => branches(e).into_iter().nth(1),
        _ => ast::nth_expr(e, 2).as_ref().map(without_parens),
    };
    let next = next.filter(|n| n.kind() == e.kind());
    (ast::first_expr(e), next)
}

/// Whether a block or subroutine around `e` declares `name`.
fn is_local(e: &SyntaxNode, name: &str) -> bool {
    use SyntaxKind::*;
    let scopes = e.ancestors().filter(|n| {
        matches!(
            n.kind(),
            FunctionDecl | TaskDecl | SeqBlock | ForStmt | ForeachStmt
        )
    });
    let mut inside = scopes.flat_map(|s| s.descendants());
    inside.any(|n| ast::name_of(&n).as_deref() == Some(name))
}

impl Elab<'_> {
    /// Reports what a declaration or statement tests or computes twice, as it
    /// is written: a parameter or a loop can make different text equal.
    pub(crate) fn repetitions(&mut self, env: &Env, item: &SyntaxNode) {
        use SyntaxKind::*;
        let new = |s| self.searched.insert(s);
        if !self.lib.span(item).is_some_and(new) || !may_repeat(item.green()) {
            return;
        }
        for e in item.descendants() {
            match e.kind() {
                BinaryExpr => self.repeated_operand(env, &e),
                IfStmt | ConditionalExpr => {
                    let before = user(&e).filter(|p| p.kind() == e.kind());
                    if before.and_then(|p| chain_link(&p).1) == Some(e.clone()) {
                        continue;
                    }
                    let links = std::iter::successors(Some(e.clone()), |e| chain_link(e).1);
                    let conds = links.filter_map(|e| chain_link(&e).0);
                    self.repeated(env, conds, Code::CondCovered, |c| {
                        format!("condition '{c}' is never true here, as an earlier one is the same")
                    });
                }
                CaseStmt => {
                    let labels = ast::children(&e, CaseItem).flat_map(|i| ast::exprs(&i));
                    self.repeated(env, labels, Code::CaseCovered, |l| {
                        format!("an earlier case item covers '{l}'")
                    });
                }
                _ => {}
            }
        }
    }

    fn repeated_operand(&mut self, env: &Env, e: &SyntaxNode) {
        use BinaryOp as B;
        let Some(op) = ast::operator(e).and_then(binary_op) else {
            return;
        };
        let same = |x: &SyntaxNode| {
            x.kind() == SyntaxKind::BinaryExpr && ast::operator(x).and_then(binary_op) == Some(op)
        };
        let mut operands = Vec::new();
        match op {
            B::LogAnd | B::LogOr | B::And | B::Or | B::Xor => {
                if user(e).is_some_and(|p| same(&p)) {
                    return;
                }
                let mut open = vec![e.clone()];
                while let Some(x) = open.pop() {
                    let x = without_parens(&x);
                    match same(&x) {
                        true => {
                            let [a, b] = ast::operands(&x);
                            open.extend([b, a].into_iter().flatten());
                        }
                        false => operands.push(x),
                    }
                }
            }
            B::Eq | B::Ne | B::Lt | B::Le | B::Gt | B::Ge | B::Sub | B::Div | B::Mod => {
                operands = ast::exprs(e).collect();
            }
            _ => return,
        }
        self.repeated(env, operands.into_iter(), Code::SameOperands, |x| {
            format!("'{x}' is an operand of '{}' more than once", op.as_str())
        });
    }

    /// Reports the first of `parts` that is written like one before it, when
    /// it reads a signal and changes nothing.
    fn repeated(
        &mut self,
        env: &Env,
        parts: impl Iterator<Item = SyntaxNode>,
        code: Code,
        message: impl Fn(&str) -> String,
    ) {
        const LONGEST: usize = 256;
        const TRIED: usize = 16;
        let mut tried = 0;
        let mut before: HashMap<Vec<String>, SyntaxNode> = HashMap::new();
        for e in parts.map(|e| without_parens(&e)) {
            if usize::from(e.text_range().len()) > LONGEST {
                continue;
            }
            let texts = tokens(&e).map(|t| t.text().to_string());
            match before.entry(texts.collect()) {
                Entry::Vacant(place) => {
                    place.insert(e);
                }
                Entry::Occupied(first) if self.is_repeated(env, first.get(), &e) => {
                    self.diag(code, self.lib.span(&e), message(&shown(&e)));
                    return;
                }
                Entry::Occupied(_) if tried == TRIED => return,
                Entry::Occupied(_) => tried += 1,
            }
        }
    }

    /// Whether `e`, which has the text of `first`, was written like it for a
    /// signal: macros may have the same text, and use an argument twice.
    fn is_repeated(&mut self, env: &Env, first: &SyntaxNode, e: &SyntaxNode) -> bool {
        let macros = |n: &SyntaxNode| -> Vec<Option<String>> {
            let expansions = tokens(n).map(|t| self.lib.token_expansion(&t));
            expansions.map(|x| x.map(|x| x.name.clone())).collect()
        };
        let around = e.parent().and_then(|p| ast::tokens(&p).next());
        let from_macro = around.is_some_and(|t| self.lib.token_expansion(&t).is_some());
        !from_macro && self.reads_signal(env, e) && macros(first) == macros(e)
    }

    fn reads_signal(&mut self, env: &Env, e: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        let mut reads = false;
        for n in e.descendants() {
            match n.kind() {
                CallExpr | SystemCallExpr | IncDecExpr | AssignExpr | Error => return false,
                // A macro that is not defined leaves no text.
                BinaryExpr | RangeExpr | SelectExpr if ast::exprs(&n).count() < 2 => return false,
                NameExpr => {
                    if let [name] = ast::path_segments(&n).as_slice() {
                        reads |= match self.lookup(env, name) {
                            Some(Sym::Const { .. } | Sym::Type(_)) => false,
                            Some(_) => true,
                            None => is_local(&n, name),
                        };
                    }
                }
                _ => {}
            }
        }
        reads
    }
}
