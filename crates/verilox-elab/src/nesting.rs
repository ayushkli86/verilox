// SPDX-License-Identifier: Apache-2.0
use crate::ir::{Expr, ExprKind, Stmt};

/// Levels that every caller's stack has room for.
const SHALLOW: usize = 64;

/// Something that nests.
pub enum Tree<'a> {
    /// An expression.
    Expr(&'a Expr),
    /// A statement.
    Stmt(&'a Stmt),
}

/// Whether some of `trees` nests too deeply to walk it on the caller's stack.
/// Each item of a `case` is a level, as in a chain of conditions.
pub fn is_deep<'a>(trees: impl IntoIterator<Item = Tree<'a>>) -> bool {
    let mut open: Vec<(Tree<'a>, usize)> = trees.into_iter().map(|t| (t, 0)).collect();
    while let Some((tree, depth)) = open.pop() {
        if depth > SHALLOW {
            return true;
        }
        let expr = |e| (Tree::Expr(e), depth + 1);
        let stmt = |s| (Tree::Stmt(s), depth + 1);
        match tree {
            Tree::Expr(e) => match &e.kind {
                ExprKind::Const(_)
                | ExprKind::Signal { .. }
                | ExprKind::Local(_)
                | ExprKind::LocalBits { .. } => {}
                ExprKind::Dynamic { index: a, .. }
                | ExprKind::Slice { base: a, .. }
                | ExprKind::Unary(_, a)
                | ExprKind::Replicate(_, a) => open.push(expr(a)),
                ExprKind::Select {
                    base: a, index: b, ..
                }
                | ExprKind::Binary(_, a, b) => open.extend([expr(a), expr(b)]),
                ExprKind::Cond(c, a, b) => open.extend([expr(c), expr(a), expr(b)]),
                ExprKind::Concat(v) | ExprKind::Call(_, v) | ExprKind::Opaque(v) => {
                    open.extend(v.iter().map(expr));
                }
            },
            Tree::Stmt(s) => match s {
                Stmt::Assign { lhs, rhs, .. } => open.extend(lhs.iter().chain([rhs]).map(expr)),
                Stmt::If {
                    cond,
                    then_branch,
                    else_branch,
                    ..
                } => {
                    open.extend([expr(cond), stmt(then_branch)]);
                    open.extend(else_branch.as_deref().map(stmt));
                }
                Stmt::Case {
                    selector,
                    items,
                    default,
                    ..
                } => {
                    open.push(expr(selector));
                    for (k, item) in items.iter().enumerate() {
                        let labels = item.labels.iter().map(Tree::Expr);
                        let trees = labels.chain([Tree::Stmt(&item.body)]);
                        open.extend(trees.map(|t| (t, depth + 1 + k)));
                    }
                    let last = default.as_deref().map(Tree::Stmt);
                    open.extend(last.map(|t| (t, depth + 1 + items.len())));
                }
                Stmt::Block(v) => open.extend(v.iter().map(stmt)),
                Stmt::Loop { body, .. } => open.push(stmt(body)),
                Stmt::Call(_, v) => open.extend(v.iter().map(expr)),
                Stmt::Return(v) => open.extend(v.as_ref().map(expr)),
                Stmt::Null => {}
            },
        }
    }
    false
}
