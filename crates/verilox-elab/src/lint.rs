// SPDX-License-Identifier: Apache-2.0
//! Findings about code that is legal and has no effect as written.

use verilox_diag::Code;
use verilox_hir::internal as ast;
use verilox_syntax::{SyntaxKind, SyntaxNode};

use crate::elab::Elab;
use crate::ir::{BinaryOp, Expr, ExprKind, UnaryOp};
use crate::range::Range;
use crate::scope::Env;
use crate::ty::Ty;

/// The result of a comparison that is the same for all values of `a` and `b`.
fn settled(op: BinaryOp, a: &Range, b: &Range) -> Option<bool> {
    use BinaryOp as B;
    match op {
        B::Lt if a.max < b.min => Some(true),
        B::Lt if a.min >= b.max => Some(false),
        B::Le if a.max <= b.min => Some(true),
        B::Le if a.min > b.max => Some(false),
        B::Gt => settled(B::Lt, b, a),
        B::Ge => settled(B::Le, b, a),
        B::Eq | B::Ne | B::CaseEq | B::CaseNe | B::WildEq | B::WildNe => {
            let mut common = a.within(b.min, b.max);
            let never = common.next().is_none();
            never.then_some(matches!(op, B::Ne | B::CaseNe | B::WildNe))
        }
        _ => None,
    }
}

fn is_constant(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Const(_) => true,
        ExprKind::Unary(UnaryOp::Plus | UnaryOp::Neg | UnaryOp::Not, x) => is_constant(x),
        _ => false,
    }
}

/// The branches of an `if`.
fn branches(s: &SyntaxNode) -> Vec<SyntaxNode> {
    let branches = s.children().filter(|c| !ast::is_expr(c.kind()));
    branches
        .filter(|c| c.kind() != SyntaxKind::Attribute)
        .collect()
}

impl Elab<'_> {
    /// Whether nothing after the statement `s` in its block runs.
    fn leaves(&mut self, env: &Env, s: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        match s.kind() {
            ReturnStmt | BreakStmt | ContinueStmt => true,
            SeqBlock => s.children().any(|c| self.leaves(env, &c)),
            IfStmt => {
                let taken = ast::exprs(s).first().map(|c| self.known_truth(env, c));
                let branches = branches(s);
                let mut leaves = |i: usize| branches.get(i).is_some_and(|b| self.leaves(env, b));
                match taken.flatten() {
                    Some(taken) => leaves(usize::from(!taken)),
                    None => leaves(0) && leaves(1),
                }
            }
            _ => false,
        }
    }

    /// Whether a constant condition or a jump before `e` keeps it from being
    /// used, or a jump or the end of a loop at run time may do so.
    fn is_dead(&mut self, env: &Env, e: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        if self.may_be_skipped() {
            return true;
        }
        let mut inner = e.clone();
        while let Some(outer) = inner.parent() {
            let sub = ast::exprs(&outer);
            let place = sub.iter().position(|x| *x == inner);
            let needed = match (outer.kind(), place) {
                (ConditionalExpr, Some(at @ 1..)) => Some(at == 1),
                (BinaryExpr, Some(1)) => match ast::operator(&outer) {
                    Some(AmpAmp | Arrow) => Some(true),
                    Some(PipePipe) => Some(false),
                    _ => None,
                },
                (IfStmt, None) => Some(branches(&outer).first() == Some(&inner)),
                (SeqBlock | FunctionDecl | TaskDecl, None) => {
                    let mut before = outer.children().take_while(|c| *c != inner);
                    if before.any(|c| self.leaves(env, &c)) {
                        return true;
                    }
                    None
                }
                (CaseStmt, None) => {
                    if sub.first().is_some_and(|s| self.is_const(env, s)) {
                        return true;
                    }
                    None
                }
                (ModuleDecl | InterfaceDecl | PackageDecl, _) => return false,
                _ => None,
            };
            if let (Some(needed), Some(cond)) = (needed, sub.first()) {
                if self.known_truth(env, cond) == Some(!needed) {
                    return true;
                }
            }
            inner = outer;
        }
        false
    }

    /// Reports the select `e` of bits or elements that `range` does not have.
    pub(crate) fn outside_select(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        range: (i64, i64),
        partly: bool,
    ) {
        let ty = ast::exprs(e).first().and_then(|b| self.expr_ty(env, b));
        let grows = |t: Ty| t.resizable || t.is_string() && t.unpacked.is_empty();
        if ty.is_none_or(grows) || self.is_dead(env, e) {
            return;
        }
        let text = ast::text(e);
        let shown = match text.char_indices().nth(40) {
            Some((i, _)) => format!("{}...", &text[..i]),
            None => text,
        };
        let partly = if partly { "partly " } else { "" };
        let message = format!("'{shown}' is {partly}outside [{}:{}]", range.0, range.1);
        let span = self.lib.span(e);
        self.diag(Code::SelectRange, span, message);
    }

    /// Whether the values of `e` are those of its width: no part is a string,
    /// an array without a fixed size or of a type that is not known.
    fn has_fixed_width(&mut self, env: &Env, e: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        e.descendants().all(|x| {
            if !matches!(x.kind(), NameExpr | MemberExpr | SelectExpr | CallExpr) {
                return true;
            }
            match self.expr_ty(env, &x) {
                Some(t) => t.is_integral() && !t.resizable,
                None => !matches!(x.kind(), MemberExpr | CallExpr),
            }
        })
    }

    /// Reports the comparison `e` of `a` with `b` when one is a constant that
    /// decides it for all values of the other. A bound with a name in it,
    /// such as a parameter or a macro, may be meant to be out of reach.
    pub(crate) fn fixed_compare(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        op: BinaryOp,
        (a, b): (&Expr, &Expr),
        signed: bool,
    ) {
        use BinaryOp as B;
        let is_const = is_constant(a);
        if is_const == is_constant(b) {
            return;
        }
        let width = a.width.max(b.width);
        let ranges = [a, b].map(|x| Range::compared(x, width, signed));
        let [Some(left), Some(right)] = &ranges else {
            return;
        };
        let Some(result) = settled(op, left, right) else {
            return;
        };
        let sub = ast::exprs(e);
        let [a, b] = sub.as_slice() else { return };
        let (constant, varying) = if is_const { (a, b) } else { (b, a) };
        let named = constant.descendants().any(|n| {
            matches!(n.kind(), SyntaxKind::NameExpr | SyntaxKind::MemberExpr)
                || ast::tokens(&n).any(|t| self.lib.token_expansion(&t).is_some())
        });
        let bound = matches!(op, B::Lt | B::Le | B::Gt | B::Ge);
        if bound && named || !self.has_fixed_width(env, varying) || self.is_dead(env, e) {
            return;
        }
        let other = if is_const { right } else { left };
        let values = match other.max {
            i64::MAX => format!("at least {}", other.min),
            max => format!("from {} to {max}", other.min),
        };
        let message = format!("comparison is always {result}, as one side is {values}");
        let span = self.lib.span(e);
        self.diag(Code::ConstCompare, span, message);
    }
}
