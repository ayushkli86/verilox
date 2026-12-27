// SPDX-License-Identifier: Apache-2.0
//! Findings about code that is legal and has no effect as written.

use verilox_const::{Bit, LogicVec};
use verilox_diag::Code;
use verilox_hir::internal as ast;
use verilox_span::Span;
use verilox_syntax::{SyntaxKind, SyntaxNode};

use crate::elab::Elab;
use crate::eval::Shape;
use crate::ir::{BinaryOp, CaseKind, Expr, ExprKind, UnaryOp};
use crate::range::Range;
use crate::repeat::without_parens;
use crate::scope::Env;
use crate::ty::Ty;
use crate::unroll::is_loop;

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

/// The value of a constant with x or z bits.
fn unknown_constant(e: &Expr) -> Option<&LogicVec> {
    match &e.kind {
        ExprKind::Const(v) if !v.is_known() => Some(v),
        _ => None,
    }
}

/// The text of `e`, cut when it is long.
pub(crate) fn shown(e: &SyntaxNode) -> String {
    let text = ast::text(e);
    match text.char_indices().nth(40) {
        Some((i, _)) => format!("{}...", &text[..i]),
        None => text,
    }
}

fn values_text(r: &Range) -> String {
    match r.max {
        i64::MAX => format!("at least {}", r.min),
        max => format!("from {} to {max}", r.min),
    }
}

/// The lowest bit from which an operand is 0 in an unsigned context.
fn zeros_from(e: &Expr) -> u32 {
    match &e.kind {
        ExprKind::Const(v) => {
            let mut from_high = (0..v.width()).rev();
            let highest = from_high.find(|i| v.get(*i) != Bit::Zero);
            highest.map_or(0, |i| i + 1)
        }
        ExprKind::Binary(..) | ExprKind::Unary(..) | ExprKind::Cond(..) => u32::MAX,
        _ => e.width,
    }
}

/// The operand of `e` that was lowered to `x`, one of `parts` or an operand
/// in them. They are `e` or the operands of `e`.
fn written(e: &SyntaxNode, parts: &[&Expr], x: &Expr) -> Option<SyntaxNode> {
    let nodes = match parts {
        [_] => vec![e.clone()],
        _ => ast::exprs(e).collect(),
    };
    let mut open: Vec<(&Expr, SyntaxNode)> = parts.iter().copied().zip(nodes).collect();
    while let Some((part, node)) = open.pop() {
        let node = without_parens(&node);
        if std::ptr::eq(part, x) {
            return Some(node);
        }
        match (&part.kind, ast::exprs(&node).collect::<Vec<_>>().as_slice()) {
            (ExprKind::Unary(_, a), [n]) => open.push((a, n.clone())),
            (ExprKind::Binary(_, a, b), [m, n]) | (ExprKind::Cond(_, a, b), [_, m, n]) => {
                open.extend([(&**a, m.clone()), (&**b, n.clone())]);
            }
            _ => {}
        }
    }
    None
}

/// The branches of an `if`.
pub(crate) fn branches(s: &SyntaxNode) -> Vec<SyntaxNode> {
    let branches = s.children().filter(|c| !ast::is_expr(c.kind()));
    branches
        .filter(|c| c.kind() != SyntaxKind::Attribute)
        .collect()
}

/// Whether a statement of `block` can keep the ones after it from running.
fn may_leave(block: &SyntaxNode) -> bool {
    use SyntaxKind::*;
    let mut statements = block.green().children().filter_map(|c| c.into_node());
    statements.any(|s| {
        matches!(
            SyntaxKind::from_raw(s.kind().0),
            ReturnStmt | BreakStmt | ContinueStmt | SeqBlock | IfStmt
        )
    })
}

impl Elab<'_> {
    /// Whether nothing after the statement `s` in its block runs.
    fn leaves(&mut self, env: &Env, s: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        match s.kind() {
            ReturnStmt | BreakStmt | ContinueStmt => true,
            SeqBlock => s.children().any(|c| self.leaves(env, &c)),
            IfStmt => {
                let taken = ast::first_expr(s)
                    .as_ref()
                    .map(|c| self.known_truth(env, c));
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
    pub(crate) fn is_dead(&mut self, env: &Env, e: &SyntaxNode) -> bool {
        use SyntaxKind::*;
        if self.may_be_skipped() {
            return true;
        }
        let mut inner = e.clone();
        while let Some(outer) = inner.parent() {
            let first = match outer.kind() {
                ConditionalExpr | BinaryExpr | IfStmt | CaseStmt => {
                    outer.children().find(|c| ast::is_expr(c.kind()))
                }
                _ => None,
            };
            let follows = first.as_ref() != Some(&inner);
            let needed = match outer.kind() {
                ConditionalExpr if follows => {
                    Some(ast::nth_expr(&outer, 1).as_ref() == Some(&inner))
                }
                BinaryExpr if follows => match ast::operator(&outer) {
                    Some(AmpAmp | Amp | Arrow) => Some(true),
                    Some(PipePipe) => Some(false),
                    _ => None,
                },
                IfStmt if follows => Some(branches(&outer).first() == Some(&inner)),
                SeqBlock | FunctionDecl | TaskDecl => {
                    let mut before = outer.children().take_while(|c| *c != inner);
                    if may_leave(&outer) && before.any(|c| self.leaves(env, &c)) {
                        return true;
                    }
                    None
                }
                CaseStmt if follows => {
                    let items = ast::children(&outer, CaseItem);
                    let labels: Vec<SyntaxNode> = items
                        .flat_map(|i| ast::exprs(&i).collect::<Vec<_>>())
                        .collect();
                    if first.iter().chain(&labels).all(|s| self.is_const(env, s)) {
                        return true;
                    }
                    None
                }
                ModuleDecl | InterfaceDecl | PackageDecl => return false,
                _ => None,
            };
            if let (Some(needed), Some(cond)) = (needed, &first) {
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
        let ty = ast::first_expr(e)
            .as_ref()
            .and_then(|b| self.expr_ty(env, b));
        let grows = |t: Ty| t.resizable || t.is_string() && t.unpacked.is_empty();
        if ty.is_none_or(grows) || self.is_dead(env, e) {
            return;
        }
        let partly = if partly { "partly " } else { "" };
        let message = format!(
            "'{}' is {partly}outside [{}:{}]",
            shown(e),
            range.0,
            range.1
        );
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
        // LRM 11.4.5: an x or z bit makes the result x where the others are
        // equal.
        let unknown = unknown_constant(if is_const { a } else { b });
        let has_known = unknown.is_some_and(|v| (0..v.width()).any(|i| v.get(i).is_known()));
        let width = a.width.max(b.width);
        let ranges = [a, b].map(|x| Range::compared(x, width, signed));
        let sub: Vec<SyntaxNode> = ast::exprs(e).collect();
        let [a, b] = sub.as_slice() else { return };
        let (constant, varying) = if is_const { (a, b) } else { (b, a) };
        let message = match (op, &ranges) {
            (B::Eq | B::Ne, _) if unknown.is_some() => {
                // A name without any known bit may have no value because of an
                // error elsewhere.
                let is_meant = has_known || !self.has_name(constant);
                let is_null = ast::has_token(constant, SyntaxKind::KwNull);
                if !is_meant || is_null || !self.is_const(env, constant) {
                    return;
                }
                let never = op == B::Eq;
                let constant = shown(constant);
                format!("comparison is never {never}, as '{constant}' has x or z bits")
            }
            (_, [Some(left), Some(right)]) => {
                let Some(result) = settled(op, left, right) else {
                    return;
                };
                let bound = matches!(op, B::Lt | B::Le | B::Gt | B::Ge);
                if bound && self.has_name(constant) {
                    return;
                }
                let values = values_text(if is_const { right } else { left });
                format!("comparison is always {result}, as one side is {values}")
            }
            _ => return,
        };
        if self.has_fixed_width(env, varying) && !self.is_dead(env, e) {
            self.diag(Code::ConstCompare, self.lib.span(e), message);
        }
    }

    /// LRM 11.8.1, 11.8.2: one unsigned operand makes the operators around it
    /// unsigned. Reports the first signed operand in `parts`, which are `e` or
    /// the operands of `e`, for which that changes a result of `width` bits.
    pub(crate) fn lost_signs(&mut self, env: &Env, e: &SyntaxNode, parts: &[&Expr], width: u32) {
        use BinaryOp as B;
        const CONSTANTS: usize = 16;
        if parts.iter().all(|x| x.signed) {
            return;
        }
        let context = parts.iter().fold(width, |w, x| w.max(x.width));
        let (mut lost, mut constants) = (None, 0);
        // An operand with fewer bits than the limit is extended in vain.
        let mut open: Vec<(&Expr, u32)> = parts.iter().map(|x| (*x, width)).collect();
        while let Some((x, limit)) = open.pop() {
            match &x.kind {
                ExprKind::Binary(op, a, b) => match op {
                    B::Add | B::Sub | B::Mul | B::Or | B::Xor | B::Xnor => {
                        open.extend([(&**b, limit), (&**a, limit)]);
                    }
                    B::And => {
                        let by = |mask: &Expr| limit.min(zeros_from(mask));
                        open.extend([(&**b, by(a)), (&**a, by(b))]);
                    }
                    B::Div | B::Mod => open.extend([(&**b, u32::MAX), (&**a, u32::MAX)]),
                    B::Shl | B::AShl => open.push((a, limit)),
                    B::Shr => open.push((a, limit.max(context))),
                    B::AShr => open.push((a, u32::MAX)),
                    _ => {}
                },
                ExprKind::Unary(UnaryOp::Plus | UnaryOp::Neg | UnaryOp::Not, a) => {
                    open.push((a, limit));
                }
                ExprKind::Cond(_, a, b) => open.extend([(&**b, limit), (&**a, limit)]),
                ExprKind::Const(_) => {}
                // A real operand, or a name that is not declared.
                ExprKind::Opaque(_) => return,
                _ if lost.is_none() && x.signed && x.width < limit && Range::of(x).min < 0 => {
                    let Some(own) = written(e, parts, x) else {
                        return;
                    };
                    if !self.is_const(env, &own) {
                        lost = Some(own);
                    } else if constants < CONSTANTS {
                        constants += 1;
                    } else {
                        return;
                    }
                }
                _ => {}
            }
        }
        let Some(own) = lost else { return };
        let user = own.ancestors().find(|n| !ast::is_expr(n.kind()));
        // The condition of a loop tests a counter, which is hardly negative.
        let counts = user.is_some_and(|n| is_loop(n.kind()));
        if counts || !self.has_fixed_width(env, &own) || self.is_dead(env, &own) {
            return;
        }
        let message = format!("'{}' loses its sign in an unsigned expression", shown(&own));
        self.diag(Code::SignLost, self.lib.span(&own), message);
    }

    /// Whether the constant `e` has a name or comes from a macro.
    fn has_name(&self, e: &SyntaxNode) -> bool {
        e.descendants().any(|n| {
            matches!(n.kind(), SyntaxKind::NameExpr | SyntaxKind::MemberExpr)
                || ast::tokens(&n).any(|t| self.lib.token_expansion(&t).is_some())
        })
    }

    /// Why the item `label` of a `case` of the given kind, with the value
    /// `value`, matches no value of the selector `tested`. `common` is what
    /// they are compared as. A label with a name may be out of reach because
    /// of a parameter.
    pub(crate) fn unmatched(
        &self,
        label: &SyntaxNode,
        kind: CaseKind,
        (value, tested): (&Expr, &Expr),
        common: Shape,
    ) -> Option<String> {
        if !is_constant(value) || is_constant(tested) {
            return None;
        }
        let why = if let Some(v) = unknown_constant(value) {
            // LRM 12.5.1: which bits match any value. A label without a known
            // bit asks for x or z on purpose.
            let bits = || (0..v.width()).map(|i| v.get(i));
            let has = |b: Bit| bits().any(|x| x == b);
            let wild = match kind {
                CaseKind::Case | CaseKind::Casez if has(Bit::X) => "casex",
                CaseKind::Case if has(Bit::Z) => "casez",
                _ => return None,
            };
            if !bits().any(|b| b.is_known()) {
                return None;
            }
            format!("only '{wild}' lets its x or z bits match any value")
        } else {
            let compared = |e: &Expr| Range::compared(e, common.width, common.signed);
            let (own, other) = (compared(value)?, compared(tested)?);
            let never = settled(BinaryOp::Eq, &own, &other) == Some(false);
            if !never || kind == CaseKind::Inside || self.has_name(label) {
                return None;
            }
            format!("the selector is {}", values_text(&other))
        };
        let label = shown(label);
        Some(format!("case item '{label}' is never chosen, as {why}"))
    }

    /// Reports the items `found` of a `case` that match no value of its
    /// selector.
    pub(crate) fn unmatched_items(
        &mut self,
        env: &Env,
        selector: &SyntaxNode,
        found: Vec<(Option<Span>, String)>,
    ) {
        if found.is_empty() || !self.has_fixed_width(env, selector) || self.is_dead(env, selector) {
            return;
        }
        for (span, message) in found {
            self.diag(Code::CaseNever, span, message);
        }
    }
}
