// SPDX-License-Identifier: Apache-2.0
//! Tagged union values (LRM 11.9) and pattern matching (LRM 12.6).

use std::collections::HashSet;
use std::rc::Rc;

use verilox_const::{Bit, LogicVec};
use verilox_diag::Code;
use verilox_hir::internal as ast;
use verilox_span::Span;
use verilox_syntax::{SyntaxKind, SyntaxNode};

use crate::elab::{convert, truth, Elab};
use crate::eval::{is_aggregate, is_structure, member_key, select_elem, Rest};
use crate::ir::{BinaryOp, CaseKind, Expr, ExprKind, Qualifier, Stmt};
use crate::lower::{
    case_kind, flatten, qualifier, resize_expr, slice_expr, takes_type, total_width,
};
use crate::scope::{Env, ItemArg};
use crate::ty::{dim_size, Base, Ty, Value};

pub(crate) fn is_pattern(k: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(
        k,
        VarPattern | WildcardPattern | TaggedPattern | StructPattern
    ) || ast::is_expr(k)
}

/// The tag and type of the member a `tagged` expression or pattern names.
fn tagged_member(ty: &Ty, node: &SyntaxNode) -> Option<(u64, Ty)> {
    let name = ast::name_of(node)?;
    let k = ty.members.iter().position(|m| m.name == name)?;
    Some((k as u64, ty.members[k].ty.clone()))
}

/// The statement of an item of `case ... matches`.
fn item_body(item: &SyntaxNode) -> Option<SyntaxNode> {
    item.children()
        .filter(|c| !is_pattern(c.kind()) && c.kind() != SyntaxKind::Attribute)
        .last()
}

/// The sub-pattern of a tagged pattern, or the pattern of a member pattern.
fn inner_pattern(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.children().find(|c| is_pattern(c.kind()))
}

/// The patterns of a struct pattern with the members they match.
fn struct_parts(ty: &Ty, node: &SyntaxNode) -> Vec<(usize, SyntaxNode)> {
    let mut out = Vec::new();
    let mut next = 0;
    for c in node.children() {
        if c.kind() == SyntaxKind::MemberPattern {
            let k = ast::name_of(&c).and_then(|n| ty.members.iter().position(|m| m.name == n));
            if let (Some(k), Some(p)) = (k, inner_pattern(&c)) {
                out.push((k, p));
            }
        } else if is_pattern(c.kind()) {
            if next < ty.members.len() {
                out.push((next, c));
            }
            next += 1;
        }
    }
    out
}

fn konst(v: LogicVec, span: Span) -> Expr {
    Expr {
        width: v.width(),
        signed: false,
        kind: ExprKind::Const(v),
        span,
    }
}

fn binary(op: BinaryOp, a: Expr, b: Expr) -> Expr {
    let span = a.span;
    Expr {
        kind: ExprKind::Binary(op, Box::new(a), Box::new(b)),
        width: 1,
        signed: false,
        span,
    }
}

fn all(conds: Vec<Expr>, span: Span) -> Expr {
    conds
        .into_iter()
        .reduce(|a, b| binary(BinaryOp::LogAnd, a, b))
        .unwrap_or_else(|| konst(LogicVec::from_u64(1, 1, false), span))
}

fn bound(env: &Env, binds: &[ItemArg]) -> Env {
    let mut inner = env.clone();
    Rc::make_mut(&mut inner.items).extend(binds.iter().cloned());
    inner
}

/// `1 value`, `2 values`.
pub(crate) fn values(count: usize) -> String {
    format!("{count} value{}", if count == 1 { "" } else { "s" })
}

/// The number of values in a positional assignment pattern.
pub(crate) fn positional(e: &SyntaxNode) -> Option<usize> {
    if e.kind() != SyntaxKind::AssignPatternExpr || e.children().any(|c| !ast::is_expr(c.kind())) {
        return None;
    }
    let given = e.children().count();
    let commas = ast::tokens(e)
        .filter(|t| t.kind() == SyntaxKind::Comma)
        .count();
    (given == commas + 1).then_some(given)
}

/// LRM 10.9: the positional pattern that an assignment target is.
pub(crate) fn target_pattern(e: &SyntaxNode) -> Option<SyntaxNode> {
    match e.kind() {
        SyntaxKind::AssignPatternExpr => positional(e).map(|_| e.clone()),
        SyntaxKind::CastExpr => target_pattern(ast::last_expr(e).as_ref()?),
        _ => None,
    }
}

/// Whether a bit of a constant pattern matches any bit.
fn is_wild(b: Bit, kind: CaseKind) -> bool {
    match kind {
        CaseKind::Casez => b == Bit::Z,
        CaseKind::Casex => !b.is_known(),
        CaseKind::Case | CaseKind::Inside => false,
    }
}

/// Whether an expression holds a `matches` condition.
pub(crate) fn has_matches(e: &SyntaxNode) -> bool {
    match e.kind() {
        SyntaxKind::MatchesExpr => true,
        SyntaxKind::BinaryExpr => {
            ast::operator(e) == Some(SyntaxKind::AmpAmpAmp)
                && ast::exprs(e).any(|x| has_matches(&x))
        }
        _ => false,
    }
}

/// Most elements an array concatenation is taken apart into.
const MAX_ELEMENTS: usize = 1 << 16;

impl Elab<'_> {
    /// LRM 10.10: the items of an array concatenation assigned to the array
    /// type `ty`, with the type of those that are arrays of elements
    /// themselves.
    pub(crate) fn array_items(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        ty: &Ty,
    ) -> Option<Vec<(SyntaxNode, Option<Ty>)>> {
        if e.kind() != SyntaxKind::ConcatExpr || !takes_type(e, ty) {
            return None;
        }
        let depth = ty.unpacked.len();
        let mut items = Vec::new();
        for x in ast::exprs(e) {
            let array = self.array_ty(env, &x);
            items.push((x, array.filter(|t| t.unpacked.len() >= depth)));
        }
        Some(items)
    }

    /// LRM 10.9: an assignment pattern has one value for each element or
    /// member of its type `ty`.
    pub(crate) fn check_pattern(&mut self, env: &Env, ty: &Ty, e: &SyntaxNode, span: Option<Span>) {
        use Base::{Byte, Int, Integer, Longint, Shortint, Time};
        let whole = matches!(ty.base, Byte | Shortint | Int | Longint | Integer | Time);
        let bits = whole.then(|| (i64::from(ty.width()) - 1, 0));
        let dim = ty.unpacked.first().or(ty.packed.first()).copied().or(bits);
        let (want, what) = match dim {
            Some(d) => (dim_size(d) as usize, "elements"),
            None if ty.base == Base::Struct => (ty.members.len(), "members"),
            None => return,
        };
        let items = self.pattern_items(env, e, ty);
        let given = items.positional.len();
        let keyed = !items.keyed.is_empty() || !items.rest.is_empty();
        if given != want && !keyed {
            let message = format!("assignment pattern has {} for {want} {what}", values(given));
            self.diag(Code::PatternCount, span, message);
        }
        let elem = match ty.unpacked.is_empty() && ty.packed.is_empty() {
            true => Ty::logic(1, false),
            false => select_elem(ty),
        };
        let part = |k: usize| match dim {
            Some(_) => Some(&elem),
            None => ty.members.get(k).map(|m| &m.ty),
        };
        for (k, x) in items.positional.iter().enumerate() {
            if let Some(t) = part(k) {
                self.shape_check(env, t, x, self.lib.span(x));
            }
        }
        let mut named = HashSet::new();
        for (key, x) in &items.keyed {
            let k = match dim {
                Some((l, r)) => self.eval_self(env, key).as_i64().and_then(|i| {
                    let k = if l <= r {
                        i.checked_sub(l)
                    } else {
                        l.checked_sub(i)
                    };
                    usize::try_from(k?).ok().filter(|k| *k < want)
                }),
                None => member_key(ty, key),
            };
            let Some(k) = k else {
                let text = ast::text(key);
                let (code, message) = match dim {
                    Some((l, r)) => (
                        Code::PatternCount,
                        format!(
                            "assignment pattern has a value for element {text} outside [{l}:{r}]"
                        ),
                    ),
                    None => (
                        Code::Undeclared,
                        format!("structure has no member '{text}'"),
                    ),
                };
                self.diag(code, self.lib.span(key), message);
                continue;
            };
            named.insert(k);
            if let Some(t) = part(k) {
                self.shape_check(env, t, x, self.lib.span(x));
            }
        }
        let nested = |x: &SyntaxNode| takes_type(x, ty);
        if items.rest.values().any(nested) {
            for k in (0..want).filter(|k| *k >= given && !named.contains(k)) {
                if let Some(t) = part(k) {
                    self.check_rest(env, &items.rest, t);
                }
                if dim.is_some() {
                    break;
                }
            }
        }
        if items.rest.is_empty() && !items.keyed.is_empty() && given == 0 && named.len() < want {
            let given = values(named.len());
            let message = format!("assignment pattern has {given} for {want} {what}");
            self.diag(Code::PatternCount, span, message);
        }
    }

    /// Checks the patterns that type keys and `default:` give to a `ty`.
    fn check_rest(&mut self, env: &Env, rest: &Rest, ty: &Ty) {
        if let Some(x) = self.rest_item(env, rest, ty) {
            self.shape_check(env, ty, &x, self.lib.span(&x));
        } else if is_structure(ty) {
            for m in ty.members.iter() {
                self.check_rest(env, rest, &m.ty);
            }
        } else if is_aggregate(ty) {
            self.check_rest(env, rest, &select_elem(ty));
        }
    }

    /// The type of an expression whose value is an unpacked array.
    pub(crate) fn array_ty(&mut self, env: &Env, x: &SyntaxNode) -> Option<Ty> {
        let ty = match x.kind() {
            SyntaxKind::ParenExpr => self.array_ty(env, ast::first_expr(x).as_ref()?),
            SyntaxKind::ConditionalExpr => self.array_ty(env, ast::nth_expr(x, 1).as_ref()?),
            _ => self.expr_ty(env, x),
        };
        ty.filter(|t| !t.unpacked.is_empty())
    }

    pub(crate) fn eval_array_concat(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        ty: &Ty,
    ) -> Option<Value> {
        let items = self.array_items(env, e, ty)?;
        let elem = select_elem(ty);
        let count = ty.unpacked.first().map_or(0, |&d| dim_size(d) as usize);
        let mut out = Vec::new();
        for (x, array) in items {
            match array.map(|from| convert(self.eval_self(env, &x), &from)) {
                Some(Value::Array(v)) => out.extend(v.into_iter().map(|v| convert(v, &elem))),
                _ => out.push(self.eval_to(env, &x, &elem)),
            }
        }
        let unknown = convert(Value::Logic(LogicVec::xs(1)), &elem);
        out.resize(count.min(MAX_ELEMENTS), unknown);
        Some(Value::Array(out))
    }

    /// An array concatenation as one concatenation, its leftmost element in
    /// the highest bits; `None` when it does not have the elements of `ty`.
    pub(crate) fn lower_array_concat(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        ty: &Ty,
        dflt: Span,
    ) -> Option<Expr> {
        let items = self.array_items(env, e, ty)?;
        let elem = select_elem(ty);
        let width = total_width(&elem);
        let mut parts = Vec::new();
        for (x, array) in items {
            let Some(from) = array else {
                parts.push(self.lower_to(env, &x, &elem, dflt));
                continue;
            };
            let value = self.lower_expr(env, &x, dflt);
            let one = select_elem(&from);
            let each = total_width(&one);
            if each == width {
                parts.push(value);
                continue;
            }
            let count = dim_size(*from.unpacked.first()?);
            let arrays = !one.unpacked.is_empty() || !elem.unpacked.is_empty();
            if arrays || count as usize > MAX_ELEMENTS {
                return None;
            }
            for k in (0..count).rev() {
                let bits = slice_expr(&value, k.checked_mul(each)?, each);
                let signed = one.signed;
                parts.push(resize_expr(Expr { signed, ..bits }, width));
            }
        }
        let total = parts.iter().map(|p| p.width).fold(0, u32::saturating_add);
        if total != total_width(ty) {
            return None;
        }
        Some(Expr {
            kind: match <[Expr; 1]>::try_from(parts) {
                Ok([one]) => one.kind,
                Err(parts) => ExprKind::Concat(parts),
            },
            width: total,
            signed: false,
            span: self.span_or(e, dflt),
        })
    }

    /// LRM 7.3.2: the tag in the high bits, the member value right-justified
    /// in the low bits, and the bits between them undefined.
    pub(crate) fn eval_tagged(&mut self, env: &Env, e: &SyntaxNode, ty: &Ty) -> Value {
        let width = total_width(ty).max(1);
        let Some((tag, member)) = tagged_member(ty, e) else {
            self.no_value(env, e);
            return Value::Logic(LogicVec::xs(width));
        };
        let mw = total_width(&member);
        let value = match ast::first_expr(e).as_ref() {
            Some(x) if mw > 0 => flatten(&self.eval_to(env, x, &member)),
            _ => None,
        };
        let mut parts = Vec::new();
        if ty.tag_width > 0 {
            parts.push(LogicVec::from_u64(ty.tag_width, tag, false));
        }
        let gap = width.saturating_sub(ty.tag_width).saturating_sub(mw);
        if gap > 0 {
            parts.push(undefined(ty, gap));
        }
        if mw > 0 {
            parts.push(value.unwrap_or_else(|| LogicVec::zeros(mw)));
        }
        let v = LogicVec::concat(&parts).unwrap_or_else(|| LogicVec::xs(width));
        Value::Logic(v)
    }

    pub(crate) fn lower_tagged(&mut self, env: &Env, e: &SyntaxNode, ty: &Ty, dflt: Span) -> Expr {
        let span = self.span_or(e, dflt);
        let width = total_width(ty).max(1);
        let Some((tag, member)) = tagged_member(ty, e) else {
            return self.opaque(env, e, dflt);
        };
        let mw = total_width(&member);
        let mut parts = Vec::new();
        if ty.tag_width > 0 {
            parts.push(konst(LogicVec::from_u64(ty.tag_width, tag, false), span));
        }
        let gap = width.saturating_sub(ty.tag_width).saturating_sub(mw);
        if gap > 0 {
            parts.push(konst(undefined(ty, gap), span));
        }
        if mw > 0 {
            parts.push(match ast::first_expr(e).as_ref() {
                Some(x) => self.lower_to(env, x, &member, span),
                None => konst(LogicVec::zeros(mw), span),
            });
        }
        Expr {
            kind: ExprKind::Concat(parts),
            width,
            signed: false,
            span,
        }
    }

    /// The type a `matches` or `case ... matches` selector is matched as.
    pub(crate) fn selector_ty(&mut self, env: &Env, x: &SyntaxNode) -> Ty {
        match self.expr_ty(env, x) {
            Some(t) => t,
            None => {
                let s = self.shape(env, x);
                Ty::logic(s.width, s.signed)
            }
        }
    }

    /// The pattern variables of `pat` matched against a value of type `ty`.
    pub(crate) fn pattern_vars(&mut self, pat: &SyntaxNode, ty: &Ty, out: &mut Vec<(String, Ty)>) {
        match pat.kind() {
            SyntaxKind::VarPattern => out.extend(ast::name_of(pat).map(|n| (n, ty.clone()))),
            SyntaxKind::TaggedPattern => {
                if let (Some((_, m)), Some(p)) = (tagged_member(ty, pat), inner_pattern(pat)) {
                    self.pattern_vars(&p, &m, out);
                }
            }
            SyntaxKind::StructPattern => {
                for (k, p) in struct_parts(ty, pat) {
                    let m = ty.members[k].ty.clone();
                    self.pattern_vars(&p, &m, out);
                }
            }
            _ => {}
        }
    }

    /// The pattern variables a condition or case item binds, for name checks.
    pub(crate) fn bound_names(&mut self, env: &Env, node: &SyntaxNode) -> Vec<(String, Ty)> {
        let mut out = Vec::new();
        match node.kind() {
            SyntaxKind::MatchesExpr => {
                let mut c = node.children();
                if let (Some(sel), Some(pat)) = (c.next(), c.next()) {
                    let ty = self.selector_ty(env, &sel);
                    self.pattern_vars(&pat, &ty, &mut out);
                }
            }
            SyntaxKind::BinaryExpr => {
                for x in ast::exprs(node) {
                    out.extend(self.bound_names(env, &x));
                }
            }
            _ => {}
        }
        out
    }

    /// LRM 12.6: the condition under which `pat` matches `val`, `None` when it
    /// always does, binding its pattern variables in `binds`. Constant
    /// patterns compare with `===`, or with the wildcards of `casez` and
    /// `casex`.
    fn lower_match_pattern(
        &mut self,
        env: &Env,
        pat: &SyntaxNode,
        val: &Expr,
        ty: &Ty,
        kind: CaseKind,
        binds: &mut Vec<ItemArg>,
    ) -> Option<Expr> {
        let span = self.span_or(pat, val.span);
        match pat.kind() {
            SyntaxKind::VarPattern => {
                if let Some(name) = ast::name_of(pat) {
                    binds.push(ItemArg {
                        name,
                        ty: ty.clone(),
                        index: 0,
                        value: None,
                        expr: Some(val.clone()),
                    });
                }
                None
            }
            SyntaxKind::WildcardPattern => None,
            SyntaxKind::TaggedPattern => {
                let Some((tag, member)) = tagged_member(ty, pat) else {
                    return Some(self.opaque(env, pat, span));
                };
                let total = total_width(ty).max(1);
                let mut conds = Vec::new();
                if ty.tag_width > 0 {
                    let t = slice_expr(val, total - ty.tag_width, ty.tag_width);
                    let want = konst(LogicVec::from_u64(ty.tag_width, tag, false), span);
                    conds.push(binary(BinaryOp::CaseEq, t, want));
                }
                if let Some(p) = inner_pattern(pat) {
                    let part = slice_expr(val, 0, total_width(&member).max(1));
                    conds.extend(self.lower_match_pattern(env, &p, &part, &member, kind, binds));
                }
                (!conds.is_empty()).then(|| all(conds, span))
            }
            SyntaxKind::StructPattern => {
                let mut conds = Vec::new();
                for (k, p) in struct_parts(ty, pat) {
                    let m = ty.members[k].clone();
                    let part = slice_expr(val, m.offset, total_width(&m.ty).max(1));
                    conds.extend(self.lower_match_pattern(env, &p, &part, &m.ty, kind, binds));
                }
                (!conds.is_empty()).then(|| all(conds, span))
            }
            _ => {
                let want = self.lower_to(env, pat, ty, span);
                let wild = |b: Bit| is_wild(b, kind);
                let mask = match &want.kind {
                    ExprKind::Const(v) if (0..v.width()).any(|i| wild(v.get(i))) => {
                        let bits: Vec<Bit> = (0..v.width())
                            .map(|i| if wild(v.get(i)) { Bit::Zero } else { Bit::One })
                            .collect();
                        Some(LogicVec::from_bits(&bits))
                    }
                    _ => None,
                };
                Some(match mask {
                    Some(m) => {
                        let masked = |x: Expr, m: &LogicVec| Expr {
                            width: x.width,
                            signed: false,
                            span: x.span,
                            kind: ExprKind::Binary(
                                BinaryOp::And,
                                Box::new(x),
                                Box::new(konst(m.clone(), span)),
                            ),
                        };
                        binary(BinaryOp::CaseEq, masked(val.clone(), &m), masked(want, &m))
                    }
                    None => binary(BinaryOp::CaseEq, val.clone(), want),
                })
            }
        }
    }

    /// LRM 12.6: whether `pat` matches the constant `val` of type `ty`, as
    /// `lower_match_pattern` decides it at run time.
    fn matches_value(
        &mut self,
        env: &Env,
        pat: &SyntaxNode,
        val: &LogicVec,
        ty: &Ty,
        kind: CaseKind,
        binds: &mut Vec<ItemArg>,
    ) -> bool {
        match pat.kind() {
            SyntaxKind::VarPattern => {
                binds.extend(ast::name_of(pat).map(|name| ItemArg {
                    name,
                    ty: ty.clone(),
                    index: 0,
                    value: Some(val.clone().with_signed(ty.signed)),
                    expr: None,
                }));
                true
            }
            SyntaxKind::WildcardPattern => true,
            SyntaxKind::TaggedPattern => {
                let Some((tag, member)) = tagged_member(ty, pat) else {
                    self.no_value(env, pat);
                    return false;
                };
                let low = total_width(ty).max(1) - ty.tag_width;
                let found = val.part_select(Some(i64::from(low)), ty.tag_width.max(1));
                if ty.tag_width > 0 && found.to_u64() != Some(tag) {
                    return false;
                }
                let part = val.part_select(Some(0), total_width(&member).max(1));
                inner_pattern(pat)
                    .is_none_or(|p| self.matches_value(env, &p, &part, &member, kind, binds))
            }
            SyntaxKind::StructPattern => struct_parts(ty, pat).into_iter().all(|(k, p)| {
                let m = ty.members[k].clone();
                let part = val.part_select(Some(m.offset.into()), total_width(&m.ty).max(1));
                self.matches_value(env, &p, &part, &m.ty, kind, binds)
            }),
            _ => match flatten(&self.eval_to(env, pat, ty)) {
                Some(want) => (0..want.width()).all(|i| {
                    let b = want.get(i);
                    is_wild(b, kind) || b == val.get(i)
                }),
                None => false,
            },
        }
    }

    /// Whether the constant condition `e` holds, and the pattern variables it
    /// binds. LRM 12.4: an unknown condition does not hold.
    pub(crate) fn cond_holds(&mut self, env: &Env, e: &SyntaxNode) -> (bool, Vec<ItemArg>) {
        let mut binds = Vec::new();
        (self.predicate_holds(env, e, &mut binds), binds)
    }

    fn predicate_holds(&mut self, env: &Env, e: &SyntaxNode, binds: &mut Vec<ItemArg>) -> bool {
        let inner;
        let at = match binds.is_empty() {
            true => env,
            false => {
                inner = bound(env, binds);
                &inner
            }
        };
        match e.kind() {
            SyntaxKind::BinaryExpr if ast::operator(e) == Some(SyntaxKind::AmpAmpAmp) => {
                let parts: Vec<SyntaxNode> = ast::exprs(e).collect();
                parts.iter().all(|x| self.predicate_holds(env, x, binds))
            }
            SyntaxKind::MatchesExpr => {
                let mut c = e.children();
                let (Some(sel), Some(pat)) = (c.next(), c.next()) else {
                    return false;
                };
                let ty = self.selector_ty(at, &sel);
                let val = flatten(&self.eval_to(at, &sel, &ty));
                val.is_some_and(|v| self.matches_value(at, &pat, &v, &ty, CaseKind::Case, binds))
            }
            _ => truth(&self.eval_self(at, e)) == Some(true),
        }
    }

    /// The statement that `case (selector) matches` runs when its selector is
    /// constant, with the pattern variables it sees.
    pub(crate) fn case_match(
        &mut self,
        env: &Env,
        s: &SyntaxNode,
        selector: &SyntaxNode,
    ) -> Option<(SyntaxNode, Vec<ItemArg>)> {
        let kind = case_kind(s);
        let ty = self.selector_ty(env, selector);
        let val = flatten(&self.eval_to(env, selector, &ty))?;
        let mut default = None;
        for item in ast::children(s, SyntaxKind::CaseItem) {
            let body = item_body(&item);
            if ast::has_token(&item, SyntaxKind::KwDefault) {
                default = body;
                continue;
            }
            let mut parts = item.children().filter(|c| is_pattern(c.kind()));
            let Some(pat) = parts.next() else { continue };
            let mut binds = Vec::new();
            let hit = self.matches_value(env, &pat, &val, &ty, kind, &mut binds)
                && parts.next().is_none_or(|guard| {
                    let guard = self.eval_self(&bound(env, &binds), &guard);
                    truth(&guard) == Some(true)
                });
            if hit {
                return body.map(|b| (b, binds));
            }
        }
        default.map(|b| (b, Vec::new()))
    }

    /// LRM 12.6.2: the condition `e matches p &&& c ...`, with the pattern
    /// variables it binds; later parts see the variables of earlier ones.
    pub(crate) fn lower_cond_predicate(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        dflt: Span,
    ) -> Option<(Expr, Vec<ItemArg>)> {
        if !has_matches(e) {
            return None;
        }
        let mut conds = Vec::new();
        let mut binds = Vec::new();
        self.predicate_parts(env, e, dflt, &mut conds, &mut binds);
        let span = self.span_or(e, dflt);
        Some((all(conds, span), binds))
    }

    fn predicate_parts(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        dflt: Span,
        conds: &mut Vec<Expr>,
        binds: &mut Vec<ItemArg>,
    ) {
        let at = bound(env, binds);
        match e.kind() {
            SyntaxKind::BinaryExpr if ast::operator(e) == Some(SyntaxKind::AmpAmpAmp) => {
                for x in ast::exprs(e) {
                    self.predicate_parts(env, &x, dflt, conds, binds);
                }
            }
            SyntaxKind::MatchesExpr => {
                let mut c = e.children();
                let (Some(sel), Some(pat)) = (c.next(), c.next()) else {
                    return;
                };
                let ty = self.selector_ty(&at, &sel);
                let val = self.lower_expr(&at, &sel, dflt);
                conds.extend(self.lower_match_pattern(&at, &pat, &val, &ty, CaseKind::Case, binds));
            }
            _ => conds.push(self.lower_expr(&at, e, dflt)),
        }
    }

    /// `cond ? a : b` whose condition matches a pattern.
    pub(crate) fn lower_cond_matches(
        &mut self,
        env: &Env,
        e: &SyntaxNode,
        dflt: Span,
    ) -> Option<Expr> {
        let sub: Vec<SyntaxNode> = ast::exprs(e).collect();
        let (c, a, b) = (sub.first()?, sub.get(1)?, sub.get(2)?);
        let (cond, binds) = self.lower_cond_predicate(env, c, dflt)?;
        let inner = bound(env, &binds);
        let a = self.lower_expr(&inner, a, dflt);
        let b = self.lower_expr(env, b, dflt);
        let (width, signed) = (a.width.max(b.width), a.signed && b.signed);
        Some(Expr {
            kind: ExprKind::Cond(Box::new(cond), Box::new(a), Box::new(b)),
            width,
            signed,
            span: self.span_or(e, dflt),
        })
    }

    /// `if (cond) ...` whose condition matches a pattern.
    pub(crate) fn lower_if_matches(
        &mut self,
        env: &mut Env,
        s: &SyntaxNode,
        cond: &SyntaxNode,
        span: Span,
    ) -> Option<Stmt> {
        let (cond, binds) = self.lower_cond_predicate(env, cond, span)?;
        let branches: Vec<SyntaxNode> = s
            .children()
            .filter(|c| !ast::is_expr(c.kind()) && c.kind() != SyntaxKind::Attribute)
            .collect();
        self.jumps.branches += 1;
        let mut inner = bound(env, &binds);
        let then = match branches.first() {
            Some(b) => self.lower_stmt(&mut inner, b, span),
            None => Stmt::Null,
        };
        let els = branches
            .get(1)
            .map(|b| Box::new(self.lower_stmt(env, b, span)));
        self.jumps.branches -= 1;
        Some(Stmt::If {
            cond,
            then_branch: Box::new(then),
            else_branch: els,
            qualifier: qualifier(s),
        })
    }

    /// LRM 12.6.1: `case (e) matches` runs the first item whose pattern
    /// matches and whose `&&&` condition holds.
    pub(crate) fn lower_case_matches(&mut self, env: &mut Env, s: &SyntaxNode, span: Span) -> Stmt {
        let kind = case_kind(s);
        let Some(selector) = ast::first_expr(s) else {
            return Stmt::Null;
        };
        let ty = self.selector_ty(env, &selector);
        let val = self.lower_expr(env, &selector, span);
        let mut arms = Vec::new();
        let mut default = None;
        self.jumps.branches += 1;
        for item in ast::children(s, SyntaxKind::CaseItem) {
            let body = item_body(&item);
            if ast::has_token(&item, SyntaxKind::KwDefault) {
                default = Some(match body {
                    Some(b) => self.lower_stmt(env, &b, span),
                    None => Stmt::Null,
                });
                continue;
            }
            let mut parts = item.children().filter(|c| is_pattern(c.kind()));
            let Some(pat) = parts.next() else { continue };
            let mut binds = Vec::new();
            let mut conds: Vec<Expr> = self
                .lower_match_pattern(env, &pat, &val, &ty, kind, &mut binds)
                .into_iter()
                .collect();
            let mut inner = bound(env, &binds);
            if let Some(guard) = parts.next() {
                conds.push(self.lower_expr(&inner, &guard, span));
            }
            let stmt = match body {
                Some(b) => self.lower_stmt(&mut inner, &b, span),
                None => Stmt::Null,
            };
            arms.push((all(conds, span), stmt));
        }
        self.jumps.branches -= 1;
        let q = qualifier(s);
        let chain = arms.into_iter().enumerate().rev().fold(
            default.map(Box::new),
            |rest, (i, (cond, body))| {
                Some(Box::new(Stmt::If {
                    cond,
                    then_branch: Box::new(body),
                    else_branch: rest,
                    qualifier: if i == 0 { q } else { Qualifier::None },
                }))
            },
        );
        chain.map_or(Stmt::Null, |s| *s)
    }
}

/// The undefined bits between the tag and a narrower member: x for a
/// 4-state union, 0 for a 2-state one.
fn undefined(ty: &Ty, width: u32) -> LogicVec {
    if ty.four_state {
        LogicVec::xs(width)
    } else {
        LogicVec::zeros(width)
    }
}
