// SPDX-License-Identifier: Apache-2.0
use crate::ir::{BinaryOp, Expr, ExprKind, UnaryOp};

/// Evenly spaced values that include all an expression can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    /// Lowest value.
    pub min: i64,
    /// Highest value.
    pub max: i64,
    /// 0 for a single value.
    step: i64,
}

impl Range {
    /// The values of `e` evaluated on its own.
    pub fn of(e: &Expr) -> Range {
        in_context(e, e.width, e.signed)
    }

    /// The values of `e` as an operand of a comparison of `width` bits;
    /// `None` for a constant that is not known or too large.
    pub fn compared(e: &Expr, width: u32, signed: bool) -> Option<Range> {
        const LARGEST: i64 = 1 << 61;
        if let ExprKind::Const(v) = &e.kind {
            let v = v.clone().with_signed(signed && e.signed).to_i64()?;
            let fits = (-LARGEST..LARGEST).contains(&v);
            return fits.then_some(Range {
                min: v,
                max: v,
                step: 0,
            });
        }
        let mut values = in_context(e, width, signed);
        // `all` ends at 62 bits.
        if values.max >= LARGEST - 1 {
            values.max = i64::MAX;
            values.min = if signed { i64::MIN } else { values.min };
        }
        Some(values)
    }

    /// The values from `lo` to `hi`, in order.
    pub fn within(&self, lo: i64, hi: i64) -> impl DoubleEndedIterator<Item = i64> {
        let step = self.step.max(1);
        let skipped = lo.saturating_sub(self.min).max(0);
        let first = skipped / step + i64::from(skipped % step > 0);
        let last = hi.min(self.max).saturating_sub(self.min).div_euclid(step);
        let min = self.min;
        (first..=last).map(move |i| min + i * step)
    }
}

/// All values of `width` bits.
fn all(width: u32, signed: bool) -> Range {
    let top = 1i64 << (width.min(62) - u32::from(signed && width > 0));
    Range {
        min: if signed { -top } else { 0 },
        max: top - 1,
        step: 1,
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// The values of `e` as an operand of an expression of `width` bits and
/// signedness `signed`, which its own operators are evaluated at (LRM 11.6.1).
fn in_context(e: &Expr, width: u32, signed: bool) -> Range {
    let any = all(width, signed);
    let leaf = all(e.width, signed && e.signed);
    let sub = |x: &Expr| in_context(x, width, signed);
    let known = |min: Option<i64>, max: Option<i64>, step: i64| match (min, max) {
        (Some(min), Some(max)) if max <= any.max => Range { min, max, step },
        _ => any,
    };
    match &e.kind {
        ExprKind::Const(v) => match v.clone().with_signed(signed && e.signed).to_i64() {
            Some(v) => Range {
                min: v,
                max: v,
                step: 0,
            },
            None => leaf,
        },
        ExprKind::Binary(op, a, b) => {
            use BinaryOp as B;
            let (a, b) = match op {
                B::Add | B::Mul | B::Div | B::Mod | B::And | B::Or | B::Xor => (sub(a), sub(b)),
                B::Shl | B::Shr | B::AShr => (sub(a), Range::of(b)),
                B::Sub | B::Xnor | B::AShl | B::Pow => return any,
                _ => return leaf,
            };
            if a.min < 0 || b.min < 0 {
                return any;
            }
            match op {
                B::Div if b.step == 0 && b.max > 0 => {
                    known(Some(a.min / b.max), Some(a.max / b.max), 1)
                }
                B::Shr | B::AShr if b.step == 0 && b.max < 62 => {
                    known(Some(a.min >> b.max), Some(a.max >> b.max), 1)
                }
                B::Div | B::Shr | B::AShr => known(Some(0), Some(a.max), 1),
                B::Or | B::Xor => {
                    let bits = i64::BITS - a.max.max(b.max).leading_zeros();
                    known(
                        Some(0),
                        1i64.checked_shl(bits).map(|v| v.wrapping_sub(1)),
                        1,
                    )
                }
                B::Add => known(
                    a.min.checked_add(b.min),
                    a.max.checked_add(b.max),
                    gcd(a.step, b.step),
                ),
                B::Mul => {
                    let steps = [(a.min, b.step), (b.min, a.step), (a.step, b.step)];
                    let step = steps.map(|(x, y)| x.checked_mul(y));
                    match step {
                        [Some(x), Some(y), Some(z)] => known(
                            a.min.checked_mul(b.min),
                            a.max.checked_mul(b.max),
                            gcd(gcd(x, y), z),
                        ),
                        _ => any,
                    }
                }
                B::Shl if b.step == 0 && b.max < 62 => {
                    let by = |v: i64| v.checked_mul(1 << b.max);
                    known(by(a.min), by(a.max), by(a.step).unwrap_or(1))
                }
                B::Mod if b.step == 0 && b.max > 0 => match a.max < b.max {
                    true => a,
                    false => known(Some(0), Some(b.max - 1), 1),
                },
                B::And => {
                    let unit = |r: Range| match (r.step, r.max) {
                        (0, v) if v > 0 => v & v.wrapping_neg(),
                        _ => 1,
                    };
                    known(Some(0), Some(a.max.min(b.max)), unit(a).max(unit(b)))
                }
                _ => any,
            }
        }
        ExprKind::Cond(_, a, b) => {
            let (a, b) = (sub(a), sub(b));
            let apart = a.min.abs_diff(b.min);
            Range {
                min: a.min.min(b.min),
                max: a.max.max(b.max),
                step: gcd(gcd(a.step, b.step), i64::try_from(apart).unwrap_or(1)),
            }
        }
        ExprKind::Concat(parts) if e.width <= 62 => {
            let mut sum = Range {
                min: 0,
                max: 0,
                step: 0,
            };
            for p in parts {
                let v = match in_context(p, p.width, p.signed) {
                    v if v.min < 0 => all(p.width, false),
                    v => v,
                };
                let shift = 1i64 << p.width.min(62);
                let shifted = |x: i64| x.checked_mul(shift);
                match (shifted(sum.min), shifted(sum.max), shifted(sum.step)) {
                    (Some(min), Some(max), Some(step)) => {
                        sum = Range {
                            min: min + v.min,
                            max: max + v.max,
                            step: gcd(step, v.step),
                        }
                    }
                    _ => return leaf,
                }
            }
            match sum.max <= leaf.max {
                true => sum,
                false => leaf,
            }
        }
        ExprKind::Call(name, args) if name == "$signed" || name == "$unsigned" => {
            match args.first().map(Range::of) {
                Some(v) if v.min >= 0 && v.max <= leaf.max => v,
                _ => leaf,
            }
        }
        ExprKind::Unary(UnaryOp::Plus, x) => sub(x),
        ExprKind::Unary(UnaryOp::Not, x) if width < 62 => {
            let x = sub(x);
            let ones = if signed { -1 } else { any.max };
            Range {
                min: ones - x.max,
                max: ones - x.min,
                step: x.step,
            }
        }
        ExprKind::Unary(UnaryOp::Neg, x) if width < 62 => match sub(x) {
            x if signed && x.min > any.min => Range {
                min: -x.max,
                max: -x.min,
                step: x.step,
            },
            x if !signed && x.min > 0 => Range {
                min: any.max - x.max + 1,
                max: any.max - x.min + 1,
                step: x.step,
            },
            _ => any,
        },
        ExprKind::Unary(UnaryOp::Not | UnaryOp::Neg, _) => any,
        _ => leaf,
    }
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

    fn local(width: u32, signed: bool) -> Expr {
        expr(ExprKind::Local("x".into()), width, signed)
    }

    fn number(v: u64, width: u32) -> Expr {
        expr(
            ExprKind::Const(LogicVec::from_u64(width, v, false)),
            width,
            false,
        )
    }

    fn binary(op: BinaryOp, a: Expr, b: Expr) -> Expr {
        let (width, signed) = (a.width.max(b.width), a.signed && b.signed);
        expr(
            ExprKind::Binary(op, Box::new(a), Box::new(b)),
            width,
            signed,
        )
    }

    fn values(e: &Expr) -> Vec<i64> {
        Range::of(e).within(i64::MIN, i64::MAX).collect()
    }

    #[test]
    fn scaled_index_keeps_its_step() {
        let scaled = binary(BinaryOp::Mul, local(2, false), number(8, 32));
        assert_eq!(values(&scaled), [0, 8, 16, 24]);
        let moved = binary(BinaryOp::Add, scaled, number(4, 32));
        assert_eq!(values(&moved), [4, 12, 20, 28]);
        let parts = vec![local(2, false), number(0, 3)];
        assert_eq!(
            values(&expr(ExprKind::Concat(parts), 5, false)),
            [0, 8, 16, 24]
        );
    }

    #[test]
    fn quotient_and_shifted_value_are_smaller() {
        let halved = binary(BinaryOp::Div, local(3, false), number(2, 32));
        assert_eq!(values(&halved), [0, 1, 2, 3]);
        let shifted = binary(BinaryOp::Shr, local(3, false), number(2, 32));
        assert_eq!(values(&shifted), [0, 1]);
        let by_zero = binary(BinaryOp::Div, local(2, false), number(0, 32));
        assert_eq!(values(&by_zero), [0, 1, 2, 3]);
    }

    #[test]
    fn overflow_gives_every_value() {
        let wraps = binary(BinaryOp::Mul, local(2, false), number(3, 3));
        assert_eq!(values(&wraps), [0, 1, 2, 3, 4, 5, 6, 7]);
        let wraps = binary(BinaryOp::Add, local(2, false), number(1, 2));
        assert_eq!(values(&wraps), [0, 1, 2, 3]);
    }

    #[test]
    fn operators_take_the_width_of_the_context() {
        let not = |x| expr(ExprKind::Unary(UnaryOp::Not, Box::new(x)), 1, false);
        let index = binary(BinaryOp::Add, not(local(1, false)), number(2, 4));
        assert!(values(&index).contains(&0) && values(&index).contains(&1));
        let compared = |e: &Expr| Range::compared(e, 4, false).unwrap();
        let of = |e: &Expr| compared(e).within(0, 15).collect::<Vec<_>>();
        assert_eq!(of(&not(local(1, false))), [14, 15]);
        let difference = binary(BinaryOp::Sub, local(1, false), local(1, false));
        assert!(of(&difference).contains(&15));
        let either = binary(BinaryOp::Or, local(2, false), local(1, false));
        assert_eq!(of(&either), [0, 1, 2, 3]);
        let minus = |v| expr(ExprKind::Unary(UnaryOp::Neg, Box::new(v)), 4, false);
        assert_eq!(of(&minus(number(1, 4))), [15]);
        assert_eq!(of(&minus(number(0, 4))).len(), 16);
    }

    #[test]
    fn signed_index_has_negative_values() {
        assert_eq!(values(&local(2, true)), [-2, -1, 0, 1]);
        assert_eq!(
            Range::of(&local(4, true)).within(-3, 2).collect::<Vec<_>>(),
            [-3, -2, -1, 0, 1, 2]
        );
    }
}
