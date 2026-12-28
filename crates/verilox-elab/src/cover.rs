// SPDX-License-Identifier: Apache-2.0
//! Whether the branches of a statement cover every value of what they test.

use verilox_const::Bit;

use crate::ir::{BinaryOp, CaseKind, Expr, ExprKind, Qualifier, Stmt};
use crate::range::Range;

/// Values with these bits, the lowest first; `None` stands for both.
type Cube = Vec<Option<bool>>;

/// Widest comparison that is looked at.
const MAX_WIDTH: u32 = 1024;

/// Most steps to find out whether sets of values cover all.
const MAX_STEPS: usize = 1 << 22;

/// How a value is compared.
#[derive(Clone, Copy)]
struct Context {
    width: u32,
    signed: bool,
}

impl Context {
    fn bit(self, v: i64, i: u32) -> bool {
        v >> i.min(63) & 1 == 1
    }

    /// Whether a 1 in bit `i` makes a number larger than a 0.
    fn counts_up(self, i: u32) -> bool {
        !(self.signed && i + 1 == self.width)
    }

    /// The values above `v`, or below it.
    fn beyond(self, v: i64, above: bool) -> impl Iterator<Item = Cube> {
        let differs = move |i: &u32| self.bit(v, *i) != (self.counts_up(*i) == above);
        (0..self.width).filter(differs).map(move |i| {
            let bit = |k: u32| match k.cmp(&i) {
                std::cmp::Ordering::Less => None,
                std::cmp::Ordering::Equal => Some(!self.bit(v, k)),
                std::cmp::Ordering::Greater => Some(self.bit(v, k)),
            };
            (0..self.width).map(bit).collect()
        })
    }

    /// The values that `e` does not have.
    fn outside(self, e: &Expr) -> Vec<Cube> {
        const LARGEST: i64 = 1 << 60;
        match Range::compared(e, self.width, self.signed) {
            Some(r) if -LARGEST < r.min && r.max < LARGEST => {
                let below = self.beyond(r.min, false);
                below.chain(self.beyond(r.max, true)).collect()
            }
            _ => Vec::new(),
        }
    }

    /// The only number that `e` can be.
    fn number(self, e: &Expr) -> Option<i64> {
        let r = Range::compared(e, self.width, self.signed)?;
        (r.min == r.max).then_some(r.min)
    }

    /// The values of 0 and 1 that match a constant label, `None` when none
    /// does or it is not constant.
    fn matching(self, label: &Expr, kind: CaseKind) -> Option<Cube> {
        let ExprKind::Const(v) = &label.kind else {
            let v = self.number(label)?;
            return Some((0..self.width).map(|i| Some(self.bit(v, i))).collect());
        };
        let v = v.clone().with_signed(self.signed).resize(self.width);
        let bit = |i| match (v.get(i), kind) {
            (Bit::Zero, _) => Some(Some(false)),
            (Bit::One, _) => Some(Some(true)),
            (Bit::Z, CaseKind::Casez) | (_, CaseKind::Casex | CaseKind::Inside) => Some(None),
            _ => None,
        };
        (0..self.width).map(bit).collect()
    }

    /// Values of `selector` for which `cond`, made of comparisons of it with
    /// constants, holds.
    fn accepted(self, cond: &Expr, selector: &Expr) -> Vec<Cube> {
        let ExprKind::Binary(op, a, b) = &cond.kind else {
            return Vec::new();
        };
        match op {
            BinaryOp::LogOr => {
                let mut out = self.accepted(a, selector);
                out.append(&mut self.accepted(b, selector));
                out
            }
            BinaryOp::LogAnd => {
                let (a, b) = (self.accepted(a, selector), self.accepted(b, selector));
                let both = |a: &Cube| b.iter().filter_map(|b| meet(a, b)).collect::<Vec<_>>();
                a.iter().flat_map(both).collect()
            }
            _ if **a != *selector || (a.signed && b.signed) != self.signed => Vec::new(),
            BinaryOp::Eq | BinaryOp::WildEq => {
                self.matching(b, CaseKind::Inside).into_iter().collect()
            }
            BinaryOp::Ge | BinaryOp::Le => {
                let own = self.matching(b, CaseKind::Case);
                let limit = self.number(b).filter(|_| own.is_some());
                let beyond = limit.map(|v| self.beyond(v, *op == BinaryOp::Ge));
                own.into_iter()
                    .chain(beyond.into_iter().flatten())
                    .collect()
            }
            _ => Vec::new(),
        }
    }
}

fn meet(a: &Cube, b: &Cube) -> Option<Cube> {
    let bit = |(a, b): (&Option<bool>, &Option<bool>)| match (a, b) {
        (Some(a), Some(b)) if a != b => None,
        (a, b) => Some(a.or(*b)),
    };
    a.iter().zip(b).map(bit).collect()
}

/// Whether every value of `width` bits is in one of `cubes`.
fn every_value(cubes: &[Cube], width: u32) -> bool {
    let lowest: Vec<usize> = cubes
        .iter()
        .map(|c| c.iter().position(Option::is_some).unwrap_or(c.len()))
        .collect();
    let mut steps = 0;
    // Bits that are open, and the sets that have the values of the others.
    let mut open: Vec<(usize, Vec<usize>)> = vec![(width as usize, (0..cubes.len()).collect())];
    while let Some((bits, among)) = open.pop() {
        if among.iter().any(|c| lowest[*c] >= bits) {
            continue;
        }
        steps += among.len();
        let Some(top) = bits.checked_sub(1).filter(|_| !among.is_empty()) else {
            return false;
        };
        if steps > MAX_STEPS {
            return false;
        }
        let with = |value: bool| -> Vec<usize> {
            let has = |c: &usize| cubes[*c].get(top).is_none_or(|b| *b != Some(!value));
            among.iter().copied().filter(has).collect()
        };
        let (zero, one) = (with(false), with(true));
        if zero.len() < among.len() || one.len() < among.len() {
            open.push((top, one));
        }
        open.push((top, zero));
    }
    true
}

/// Whether the constant labels of a `case` match every value of 0 and 1 that
/// its selector can have (LRM 12.5).
pub fn covers_all(selector: &Expr, labels: &[&Expr], kind: CaseKind) -> bool {
    let context = Context {
        width: labels.iter().fold(selector.width, |w, l| w.max(l.width)),
        signed: selector.signed && labels.iter().all(|l| l.signed),
    };
    if context.width == 0 || context.width > MAX_WIDTH {
        return false;
    }
    let mut cubes: Vec<Cube> = Vec::new();
    cubes.extend(labels.iter().filter_map(|l| context.matching(l, kind)));
    if cubes.is_empty() {
        return false;
    }
    cubes.append(&mut context.outside(selector));
    every_value(&cubes, context.width)
}

/// Whether one of `conds`, comparisons of `selector` with constants and what
/// `&&` and `||` make of them, holds for every value of 0 and 1.
pub(crate) fn one_holds(selector: &Expr, conds: &[&Expr]) -> bool {
    let mut context = Context {
        width: selector.width,
        signed: selector.signed,
    };
    for cond in conds {
        cond.visit(&mut |e| {
            if let ExprKind::Binary(_, a, b) = &e.kind {
                if **a == *selector {
                    context.width = context.width.max(b.width);
                    context.signed &= b.signed;
                }
            }
        });
    }
    if context.width == 0 || context.width > MAX_WIDTH {
        return false;
    }
    let mut cubes = context.outside(selector);
    cubes.extend(conds.iter().flat_map(|c| context.accepted(c, selector)));
    every_value(&cubes, context.width)
}

/// Whether an `if` with this qualifier and `else` branch is declared to take
/// one of its branches, the last of which has no `else` (LRM 12.4.2). A
/// register still keeps its value when none is taken.
pub fn declared_full(qualifier: Qualifier, else_branch: Option<&Stmt>) -> bool {
    if !matches!(qualifier, Qualifier::Unique | Qualifier::Priority) {
        return false;
    }
    let mut rest = else_branch;
    while let Some(Stmt::If { else_branch, .. }) = rest {
        rest = else_branch.as_deref();
    }
    rest.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilox_const::LogicVec;
    use verilox_span::{SourceDb, Span};

    fn expr(kind: ExprKind, width: u32, signed: bool) -> Expr {
        let span = Span::new(SourceDb::new().add("a.sv", ""), 0, 0);
        Expr {
            kind,
            width,
            signed,
            span,
        }
    }

    fn selector(width: u32, signed: bool) -> Expr {
        expr(ExprKind::Local("s".into()), width, signed)
    }

    fn label(bits: &str, signed: bool) -> Expr {
        let bits: Vec<Bit> = bits
            .chars()
            .rev()
            .map(|c| match c {
                '0' => Bit::Zero,
                '1' => Bit::One,
                'x' => Bit::X,
                _ => Bit::Z,
            })
            .collect();
        let v = LogicVec::from_bits(&bits).with_signed(signed);
        expr(ExprKind::Const(v.clone()), v.width(), signed)
    }

    fn covers(s: &Expr, labels: &[&str], kind: CaseKind) -> bool {
        let labels: Vec<Expr> = labels.iter().map(|l| label(l, s.signed)).collect();
        covers_all(s, &labels.iter().collect::<Vec<_>>(), kind)
    }

    #[test]
    fn wildcards_count_for_their_kind() {
        let s = selector(3, false);
        let labels = ["1??", "01?", "001", "000"];
        assert!(covers(&s, &labels, CaseKind::Casez));
        assert!(!covers(&s, &labels, CaseKind::Case));
        assert!(!covers(&s, &labels[..3], CaseKind::Casez));
        let labels = ["1xx", "0??"];
        assert!(covers(&s, &labels, CaseKind::Casex));
        assert!(covers(&s, &labels, CaseKind::Inside));
        assert!(!covers(&s, &labels, CaseKind::Casez));
    }

    #[test]
    fn wide_labels_cover_the_values_of_a_narrow_selector() {
        let labels = ["00000", "00001", "00010", "00011"];
        assert!(covers(&selector(2, false), &labels, CaseKind::Case));
        assert!(!covers(&selector(3, false), &labels, CaseKind::Case));
        let labels = ["00000", "00001", "11110", "11111"];
        assert!(covers(&selector(2, true), &labels, CaseKind::Case));
        assert!(!covers(&selector(2, false), &labels, CaseKind::Case));
    }

    #[test]
    fn wide_selectors() {
        let s = selector(64, false);
        let any = "?".repeat(63);
        let labels = [format!("1{any}"), format!("0{any}")];
        assert!(covers(&s, &[&labels[0], &labels[1]], CaseKind::Casez));
        assert!(!covers(&s, &[&labels[1]], CaseKind::Casez));
        let every: Vec<String> = (0..4096).map(|i| format!("{i:012b}")).collect();
        let every: Vec<&str> = every.iter().map(String::as_str).collect();
        assert!(covers(&selector(12, false), &every, CaseKind::Case));
        assert!(!covers(&selector(12, false), &every[1..], CaseKind::Case));
    }

    #[test]
    fn ranges_cover_what_is_between() {
        let compare = |op, s: &Expr, l: &str| {
            let sides = (Box::new(s.clone()), Box::new(label(l, s.signed)));
            expr(ExprKind::Binary(op, sides.0, sides.1), 1, false)
        };
        let both = |a, b| {
            let and = ExprKind::Binary(BinaryOp::LogAnd, Box::new(a), Box::new(b));
            expr(and, 1, false)
        };
        for signed in [false, true] {
            let s = selector(4, signed);
            let (lowest, highest) = if signed {
                ("1000", "0111")
            } else {
                ("0000", "1111")
            };
            let low = both(
                compare(BinaryOp::Ge, &s, lowest),
                compare(BinaryOp::Le, &s, "0001"),
            );
            let high = both(
                compare(BinaryOp::Ge, &s, "0010"),
                compare(BinaryOp::Le, &s, highest),
            );
            assert!(one_holds(&s, &[&low, &high]));
            assert!(!one_holds(&s, &[&low]));
            let next = both(
                compare(BinaryOp::Ge, &s, "0011"),
                compare(BinaryOp::Le, &s, highest),
            );
            assert!(!one_holds(&s, &[&low, &next]));
            let between = compare(BinaryOp::Eq, &s, "0010");
            assert!(one_holds(&s, &[&low, &next, &between]));
        }
    }
}
