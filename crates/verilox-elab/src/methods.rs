// SPDX-License-Identifier: Apache-2.0
use verilox_const::LogicVec;
use verilox_hir::internal as ast;
use verilox_span::Span;
use verilox_syntax::{SyntaxKind, SyntaxNode};

use crate::elab::Elab;
use crate::eval::{char_bits, select_elem, string_ty, text_of, Shape, INT};
use crate::ir::{BinaryOp, Expr, ExprKind};
use crate::lower::{flatten, isolate, resize_expr, slice_expr, with_sign};
use crate::scope::{Env, ItemArg};
use crate::ty::{Base, Ty, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Method {
    First,
    Last,
    Num,
    Next,
    Prev,
    Name,
    Reduce(BinaryOp),
    Len,
    Getc,
    Substr,
    ToUpper,
    ToLower,
    Compare,
    Icompare,
    /// `atoi` and the like, with the base of the digits.
    Integer(u32),
    AtoReal,
}

/// A call of an enum method (LRM 6.19.5), of an array reduction method
/// (LRM 7.12.3) on a fixed-size array or of a string method (LRM 6.16).
pub(crate) struct MethodCall {
    pub method: Method,
    pub base: SyntaxNode,
    /// The type of the object.
    pub ty: Ty,
    pub args: Vec<SyntaxNode>,
    pub with: Option<With>,
}

/// The `with` clause of a reduction: the iterator name, the expression
/// and its type, which the result has (LRM 7.12.3).
pub(crate) struct With {
    pub name: String,
    pub expr: SyntaxNode,
    pub ty: Ty,
}

impl With {
    fn bind(&self, env: &Env, item: ItemArg) -> Env {
        let mut items = env.items.as_ref().clone();
        items.push(item);
        Env {
            items: std::rc::Rc::new(items),
            ..env.clone()
        }
    }
}

impl MethodCall {
    pub(crate) fn ty(&self) -> Ty {
        match self.method {
            Method::Num | Method::Len | Method::Compare | Method::Icompare => Ty::int(),
            Method::Integer(_) => Ty::integer(),
            Method::AtoReal => Ty::simple(Base::Real, 64, true),
            Method::Getc => select_elem(&self.ty),
            Method::Name => string_ty(),
            Method::Reduce(_) => match &self.with {
                Some(w) => w.ty.clone(),
                None => select_elem(&self.ty),
            },
            _ => self.ty.clone(),
        }
    }

    pub(crate) fn shape(&self) -> Shape {
        match self.method {
            Method::Num | Method::Len => INT,
            _ => {
                let t = self.ty();
                Shape {
                    width: t.width().max(1),
                    signed: t.signed,
                }
            }
        }
    }

    fn values(&self) -> &[(String, LogicVec)] {
        &self.ty.enum_values
    }

    /// LRM 6.19.5.3: a value that is not in the enum steps to the default
    /// value of the type.
    fn outside(&self) -> LogicVec {
        let w = self.ty.width().max(1);
        if self.ty.four_state {
            LogicVec::xs(w)
        } else {
            LogicVec::zeros(w)
        }
    }

    /// The index of the element at position `p` from the left.
    fn index_at(&self, p: u32) -> i64 {
        match self.ty.unpacked.first() {
            Some(&(l, r)) if r < l => l - i64::from(p),
            Some(&(l, _)) => l + i64::from(p),
            None => i64::from(p),
        }
    }

    fn step(&self, from: usize, n: u64) -> &LogicVec {
        let len = self.values().len();
        let n = (n % len as u64) as usize;
        let at = match self.method {
            Method::Prev => (from + len - n) % len,
            _ => (from + n) % len,
        };
        &self.values()[at].1
    }
}

fn method_of(name: &str) -> Option<Method> {
    Some(match name {
        "first" => Method::First,
        "last" => Method::Last,
        "num" => Method::Num,
        "next" => Method::Next,
        "prev" => Method::Prev,
        "name" => Method::Name,
        "len" => Method::Len,
        "getc" => Method::Getc,
        "substr" => Method::Substr,
        "toupper" => Method::ToUpper,
        "tolower" => Method::ToLower,
        "compare" => Method::Compare,
        "icompare" => Method::Icompare,
        "atoi" => Method::Integer(10),
        "atohex" => Method::Integer(16),
        "atooct" => Method::Integer(8),
        "atobin" => Method::Integer(2),
        "atoreal" => Method::AtoReal,
        "sum" => Method::Reduce(BinaryOp::Add),
        "product" => Method::Reduce(BinaryOp::Mul),
        "and" => Method::Reduce(BinaryOp::And),
        "or" => Method::Reduce(BinaryOp::Or),
        "xor" => Method::Reduce(BinaryOp::Xor),
        _ => return None,
    })
}

fn same_bits(a: &LogicVec, b: &LogicVec) -> bool {
    a.width() == b.width() && (0..a.width()).all(|i| a.get(i) == b.get(i))
}

fn reduce(op: BinaryOp, a: &LogicVec, b: &LogicVec) -> LogicVec {
    match op {
        BinaryOp::Add => a.add(b),
        BinaryOp::Mul => a.mul(b),
        BinaryOp::And => a.and(b),
        BinaryOp::Or => a.or(b),
        _ => a.xor(b),
    }
}

impl Elab<'_> {
    /// The method call `e` is, when its object is an enum or a fixed-size
    /// unpacked array of integral elements.
    pub(crate) fn method_call(&mut self, env: &Env, e: &SyntaxNode) -> Option<MethodCall> {
        let (member, list, clause) = match e.kind() {
            SyntaxKind::CallExpr => (
                ast::child(e, SyntaxKind::MemberExpr)?,
                ast::child(e, SyntaxKind::ArgList),
                ast::child(e, SyntaxKind::WithClause),
            ),
            SyntaxKind::MemberExpr => (e.clone(), None, None),
            _ => return None,
        };
        let method = method_of(&ast::name_of(&member)?)?;
        let base = ast::first_expr(&member)?;
        let ty = self.expr_ty(env, &base)?;
        let fits = match method {
            Method::Reduce(_) => {
                ty.unpacked.len() == 1 && !ty.resizable && select_elem(&ty).is_integral()
            }
            Method::First
            | Method::Last
            | Method::Num
            | Method::Next
            | Method::Prev
            | Method::Name => {
                ty.base == Base::Enum
                    && ty.unpacked.is_empty()
                    && ty.enum_values.first().map(|v| v.1.width()) == Some(ty.width())
            }
            _ => ty.is_string() && ty.unpacked.is_empty(),
        };
        if !fits {
            return None;
        }
        let args: Vec<SyntaxNode> = list
            .map(|l| l.children().flat_map(|a| ast::exprs(&a)).collect())
            .unwrap_or_default();
        let with = match clause {
            Some(c) => {
                if !matches!(method, Method::Reduce(_)) || args.len() > 1 {
                    return None;
                }
                let name = match args.first() {
                    Some(a) if a.kind() == SyntaxKind::NameExpr => {
                        match ast::path_segments(a).as_slice() {
                            [n] => n.clone(),
                            _ => return None,
                        }
                    }
                    Some(_) => return None,
                    None => "item".to_string(),
                };
                let expr = ast::first_expr(&c)?;
                let mut w = With {
                    name,
                    expr,
                    ty: Ty::int(),
                };
                let probe = w.bind(env, self.item(&ty, &w, 0, None, None));
                let s = self.shape(&probe, &w.expr);
                w.ty = Ty::logic(s.width.max(1), s.signed);
                return Some(MethodCall {
                    method,
                    base,
                    ty,
                    args: Vec::new(),
                    with: Some(w),
                });
            }
            None => None,
        };
        let (least, most) = match method {
            Method::Next | Method::Prev => (0, 1),
            Method::Getc | Method::Compare | Method::Icompare => (1, 1),
            Method::Substr => (2, 2),
            _ => (0, 0),
        };
        if !(least..=most).contains(&args.len()) {
            return None;
        }
        Some(MethodCall {
            method,
            base,
            ty,
            args,
            with,
        })
    }

    /// Where the `with` expression of `m` is read, with its iterator
    /// bound to an element of unknown value, and the expression.
    pub(crate) fn with_scope(&self, env: &Env, m: &MethodCall) -> Option<(Env, SyntaxNode)> {
        let w = m.with.as_ref()?;
        let at = w.bind(env, self.item(&m.ty, w, 0, None, None));
        Some((at, w.expr.clone()))
    }

    fn item(
        &self,
        array: &Ty,
        w: &With,
        index: i64,
        value: Option<LogicVec>,
        expr: Option<Expr>,
    ) -> ItemArg {
        ItemArg {
            name: w.name.clone(),
            ty: select_elem(array),
            index,
            value,
            expr,
        }
    }

    pub(crate) fn method_is_const(&mut self, env: &Env, m: &MethodCall) -> bool {
        match m.method {
            Method::First | Method::Last | Method::Num => true,
            Method::Reduce(_) => {
                if !self.is_const(env, &m.base) {
                    return false;
                }
                match &m.with {
                    Some(w) => {
                        let zero = LogicVec::zeros(select_elem(&m.ty).width().max(1));
                        let probe = w.bind(env, self.item(&m.ty, w, 0, Some(zero), None));
                        self.is_const(&probe, &w.expr)
                    }
                    None => true,
                }
            }
            _ => self.is_const(env, &m.base) && m.args.iter().all(|a| self.is_const(env, a)),
        }
    }

    /// LRM 6.19.5.3: the count is an `int unsigned`.
    fn step_count(&mut self, env: &Env, m: &MethodCall) -> Option<u64> {
        let Some(a) = m.args.first() else {
            return Some(1);
        };
        if !self.is_const(env, a) {
            return None;
        }
        let count = Ty::simple(Base::Int, 32, false);
        flatten(&self.eval_to(env, a, &count))?.to_u64()
    }

    /// The value of a method call whose operands are constant.
    pub(crate) fn method_value(&mut self, env: &Env, m: &MethodCall) -> Option<Value> {
        let values = m.values();
        let int = |v: i64| Some(Value::Logic(LogicVec::from_i64(32, v, true)));
        match m.method {
            Method::First => values.first().map(|v| Value::Logic(v.1.clone())),
            Method::Last => values.last().map(|v| Value::Logic(v.1.clone())),
            Method::Num => int(values.len() as i64),
            Method::Next | Method::Prev | Method::Name => {
                let v = flatten(&self.eval_to(env, &m.base, &m.ty))?;
                let at = values.iter().position(|(_, x)| same_bits(x, &v));
                if m.method == Method::Name {
                    let name = at.and_then(|i| values.get(i)).map(|(n, _)| n.clone());
                    return Some(Value::Str(name.unwrap_or_default()));
                }
                let n = self.step_count(env, m)?;
                Some(Value::Logic(match at {
                    Some(i) => m.step(i, n).clone(),
                    None => m.outside(),
                }))
            }
            Method::Reduce(op) => {
                let Value::Array(items) = self.eval_self(env, &m.base) else {
                    return None;
                };
                let elem = select_elem(&m.ty);
                let ew = elem.width().max(1);
                let s = m.shape();
                let (w, signed) = (s.width, s.signed);
                let mut acc: Option<LogicVec> = None;
                for (p, item) in items.iter().enumerate() {
                    let v = flatten(item)?.resize(ew).with_signed(elem.signed);
                    let v = match &m.with {
                        Some(x) => {
                            let at = m.index_at(p as u32);
                            let bound = x.bind(env, self.item(&m.ty, x, at, Some(v), None));
                            self.eval_at(&bound, &x.expr, s)
                        }
                        None => v,
                    }
                    .resize(w)
                    .with_signed(signed);
                    acc = Some(match acc {
                        Some(a) => reduce(op, &a, &v).resize(w).with_signed(signed),
                        None => v,
                    });
                }
                acc.map(Value::Logic)
            }
            _ => self.string_method(env, m),
        }
    }

    fn string_method(&mut self, env: &Env, m: &MethodCall) -> Option<Value> {
        let Value::Str(s) = self.eval_self(env, &m.base) else {
            return None;
        };
        let int = |v: i64| Some(Value::Logic(LogicVec::from_i64(32, v, true)));
        let mut index = |k: usize| self.eval_self(env, m.args.get(k)?).as_i64();
        match m.method {
            Method::Len => int(s.len() as i64),
            Method::Getc => Some(Value::Logic(char_bits(&s, index(0)?))),
            Method::Substr => {
                let (from, to) = (usize::try_from(index(0)?), usize::try_from(index(1)?));
                let part = from
                    .ok()
                    .zip(to.ok())
                    .and_then(|(a, b)| s.as_bytes().get(a..=b));
                Some(Value::Str(text_of(part.unwrap_or_default().to_vec())))
            }
            Method::ToUpper => Some(Value::Str(s.to_ascii_uppercase())),
            Method::ToLower => Some(Value::Str(s.to_ascii_lowercase())),
            Method::Compare | Method::Icompare => {
                let Value::Str(t) = self.eval_to(env, m.args.first()?, &string_ty()) else {
                    return None;
                };
                int(match m.method {
                    Method::Compare => s.as_bytes().cmp(t.as_bytes()),
                    _ => s.to_ascii_lowercase().cmp(&t.to_ascii_lowercase()),
                } as i64)
            }
            Method::Integer(radix) => {
                let (negative, digits) = match s.strip_prefix('-') {
                    Some(rest) => (true, rest),
                    None => (false, s.as_str()),
                };
                let digits = digits.chars().filter(|&c| c != '_');
                let value = digits.map_while(|c| c.to_digit(radix)).fold(0i64, |v, d| {
                    v.wrapping_mul(radix.into()).wrapping_add(d.into())
                });
                int(if negative {
                    value.wrapping_neg()
                } else {
                    value
                })
            }
            Method::AtoReal => {
                let number =
                    |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E');
                let end = s.find(|c| !number(c)).unwrap_or(s.len()).min(1 << 10);
                let known = (0..=end).rev().find_map(|k| s.get(..k)?.parse().ok());
                Some(Value::Real(known.unwrap_or(0.0)))
            }
            _ => None,
        }
    }

    /// `next` and `prev` with a constant count as a chain of `?:` over the
    /// enum values, and reductions over the array elements.
    pub(crate) fn lower_method(
        &mut self,
        env: &Env,
        m: &MethodCall,
        span: Span,
        dflt: Span,
    ) -> Option<Expr> {
        let s = m.shape();
        let mk = |kind, width, signed| Expr {
            kind,
            width,
            signed,
            span,
        };
        let konst = |v: LogicVec| {
            let (w, sg) = (v.width(), v.is_signed());
            mk(ExprKind::Const(v), w, sg)
        };
        match m.method {
            Method::Next | Method::Prev => {
                let n = self.step_count(env, m)?;
                let base = self.lower_expr(env, &m.base, dflt);
                if base.width != s.width {
                    return None;
                }
                let sg = s.signed;
                let typed = |v: &LogicVec| v.clone().resize(s.width).with_signed(sg);
                let mut out = konst(m.outside().with_signed(sg));
                for (i, (_, v)) in m.values().iter().enumerate().rev() {
                    let hit = mk(
                        ExprKind::Binary(
                            BinaryOp::Eq,
                            Box::new(base.clone()),
                            Box::new(konst(typed(v))),
                        ),
                        1,
                        false,
                    );
                    let to = konst(typed(m.step(i, n)));
                    out = mk(
                        ExprKind::Cond(Box::new(hit), Box::new(to), Box::new(out)),
                        s.width,
                        sg,
                    );
                }
                Some(isolate(out))
            }
            Method::Reduce(op) => {
                let base = self.lower_expr(env, &m.base, dflt);
                let count = m.ty.unpacked.first().map(|&d| crate::ty::dim_size(d))?;
                let elem = select_elem(&m.ty);
                let ew = elem.width().max(1);
                let w = s.width;
                if base.width != ew.checked_mul(count)? {
                    return None;
                }
                let mut acc: Option<Expr> = None;
                for k in (0..count).rev() {
                    let mut item = slice_expr(&base, k * ew, ew);
                    item.signed = elem.signed;
                    if let Some(x) = &m.with {
                        let at = m.index_at(count - 1 - k);
                        let bound = x.bind(env, self.item(&m.ty, x, at, None, Some(item)));
                        let v = self.lower_sized(&bound, &x.expr, span, w);
                        item = with_sign(resize_expr(v, w), s.signed);
                    }
                    acc = Some(match acc {
                        Some(a) => mk(
                            ExprKind::Binary(op, Box::new(a), Box::new(item)),
                            w,
                            s.signed,
                        ),
                        None => item,
                    });
                }
                acc.map(isolate)
            }
            _ if self.method_is_const(env, m) => match self.method_value(env, m)? {
                Value::Logic(v) => Some(konst(v.with_signed(s.signed))),
                _ => None,
            },
            _ => None,
        }
    }
}
