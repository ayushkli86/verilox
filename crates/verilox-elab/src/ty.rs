// SPDX-License-Identifier: Apache-2.0
use std::fmt::Write;
use std::sync::Arc;

use verilox_const::LogicVec;
use verilox_span::Span;

/// Built-in base of a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Base {
    /// `logic`, also implicit net types.
    Logic,
    /// `bit`.
    Bit,
    /// `reg`.
    Reg,
    /// `byte`.
    Byte,
    /// `shortint`.
    Shortint,
    /// `int`.
    Int,
    /// `longint`.
    Longint,
    /// `integer`.
    Integer,
    /// `time`.
    Time,
    /// `real` and `realtime`.
    Real,
    /// `shortreal`.
    Shortreal,
    /// `string`.
    String,
    /// `chandle`, `event`, `void`, and types that are not modeled.
    Other,
    /// Packed struct.
    Struct,
    /// Packed union.
    Union,
    /// Enum with its base.
    Enum,
}

/// A packed struct or union member, with its offset from bit 0.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Member {
    /// Member name.
    pub name: String,
    /// Member type.
    pub ty: Ty,
    /// Offset of the member's least significant bit.
    pub offset: u32,
    /// What the member of a variable starts with (LRM 7.2.2).
    pub(crate) default: Option<Value>,
}

/// A data type with its dimensions resolved to numbers.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Ty {
    /// Base type.
    pub base: Base,
    /// Signedness.
    pub signed: bool,
    /// Width of one element before packed dimensions.
    pub elem_width: u32,
    /// Packed dimensions as `(left, right)`, outermost first.
    pub packed: Vec<(i64, i64)>,
    /// Unpacked dimensions as `(left, right)`, outermost first.
    pub unpacked: Vec<(i64, i64)>,
    /// Struct or union members, first declared first.
    pub members: Arc<[Member]>,
    /// Enum constants and values.
    pub enum_values: Arc<[(String, LogicVec)]>,
    /// Name shown for typedef'd types, such as `pkt_t` or `p::word_t`.
    pub name: Option<String>,
    /// Holds x and z; 2-state types turn them into 0.
    pub four_state: bool,
    /// Has a queue, dynamic or associative dimension, which `unpacked`
    /// leaves out.
    pub(crate) resizable: bool,
    /// Tag bits of a tagged union, above its members (LRM 7.3.2); 0 for
    /// every other type.
    pub tag_width: u32,
    /// The declaration of an enum, structure or union: those from different
    /// declarations are different types (LRM 6.22.1).
    pub(crate) origin: Option<Span>,
    /// Typedef name of the element that the outermost packed dimensions,
    /// so many of them, are over.
    pub(crate) elem_name: Option<Box<(String, u32)>>,
    /// Whether what is left after one, two and so on of the packed
    /// dimensions are selected is signed, from the lowest bit on.
    pub(crate) elem_signs: u64,
    /// How many of the last unpacked dimensions are part of `name`.
    pub(crate) name_dims: u32,
    /// A `packed` structure or union.
    pub(crate) is_packed: bool,
    /// Members of a structure or union without members of their own, counted
    /// through the structures in it, and how deep these nest.
    pub(crate) leaves: u32,
    pub(crate) depth: u32,
}

/// LRM 6.22.1: whether two types match. Typedef names do not matter, `reg`
/// is `logic`, and `int` is `bit signed [31:0]`.
pub(crate) fn types_match(a: &Ty, b: &Ty) -> bool {
    let shape = |t: &Ty| {
        let (base, atom) = match t.base {
            Base::Reg => (Base::Logic, false),
            Base::Integer | Base::Time => (Base::Logic, true),
            Base::Byte | Base::Shortint | Base::Int | Base::Longint => (Base::Bit, true),
            b => (b, false),
        };
        let whole = atom && t.elem_width > 1;
        let range = whole.then(|| (i64::from(t.elem_width) - 1, 0));
        (base, if whole { 1 } else { t.elem_width }, range)
    };
    let ((x, xw, xr), (y, yw, yr)) = (shape(a), shape(b));
    x == y
        && a.signed == b.signed
        && xw == yw
        && a.packed.iter().chain(&xr).eq(b.packed.iter().chain(&yr))
        && a.elem_signs == b.elem_signs
        && a.unpacked == b.unpacked
        && a.four_state == b.four_state
        && a.resizable == b.resizable
        && a.origin == b.origin
        && same_values(a, b)
        && (Arc::ptr_eq(&a.members, &b.members)
            || a.members.len() == b.members.len()
                && a.members.iter().zip(b.members.iter()).all(|(x, y)| {
                    x.name == y.name && x.offset == y.offset && types_match(&x.ty, &y.ty)
                }))
}

pub(crate) fn same_values(a: &Ty, b: &Ty) -> bool {
    Arc::ptr_eq(&a.enum_values, &b.enum_values) || a.enum_values == b.enum_values
}

/// Place of index `i` in a dimension, counted from its left bound.
pub(crate) fn place((l, r): (i64, i64), i: i64) -> Option<usize> {
    let from_left = if l <= r {
        i.checked_sub(l)
    } else {
        l.checked_sub(i)
    };
    usize::try_from(from_left?).ok()
}

pub(crate) fn dim_size((l, r): (i64, i64)) -> u32 {
    l.abs_diff(r).saturating_add(1).min(u64::from(u32::MAX)) as u32
}

/// Most elements of an array whose constant value is kept, one by one.
pub(crate) const MAX_ELEMENTS: u64 = 1 << 20;

impl Ty {
    /// Whether a constant of this type is kept.
    pub(crate) fn holds_constant(&self) -> bool {
        fn elements(t: &Ty) -> u64 {
            let members = t.members.iter().map(|m| elements(&m.ty));
            let each = members.fold(0, u64::saturating_add).max(1);
            let dims = t.unpacked.iter().map(|&d| u64::from(dim_size(d)));
            dims.fold(each, u64::saturating_mul)
        }
        elements(self) <= MAX_ELEMENTS
    }

    /// A type of `base` with element width `width`.
    pub fn simple(base: Base, width: u32, signed: bool) -> Ty {
        Ty {
            base,
            signed,
            elem_width: width,
            packed: Vec::new(),
            unpacked: Vec::new(),
            members: Arc::default(),
            enum_values: Arc::default(),
            name: None,
            four_state: matches!(
                base,
                Base::Logic
                    | Base::Reg
                    | Base::Integer
                    | Base::Time
                    | Base::Struct
                    | Base::Union
                    | Base::Enum
            ),
            resizable: false,
            tag_width: 0,
            origin: None,
            elem_name: None,
            elem_signs: 0,
            name_dims: 0,
            is_packed: false,
            leaves: 0,
            depth: 0,
        }
    }

    /// `logic [width-1:0]`, or scalar `logic` for width 1.
    pub fn logic(width: u32, signed: bool) -> Ty {
        let mut t = Ty::simple(Base::Logic, 1, signed);
        if width > 1 {
            t.packed.push((i64::from(width) - 1, 0));
        }
        t
    }

    /// `int`.
    pub fn int() -> Ty {
        Ty::simple(Base::Int, 32, true)
    }

    /// `integer`, the type of genvars and unsized literals.
    pub fn integer() -> Ty {
        Ty::simple(Base::Integer, 32, true)
    }

    /// Packed width in bits.
    pub fn width(&self) -> u32 {
        self.packed
            .iter()
            .fold(self.elem_width, |w, &d| w.saturating_mul(dim_size(d)))
    }

    /// Sizes of the unpacked dimensions, outermost first.
    pub fn unpacked_sizes(&self) -> Vec<u32> {
        self.unpacked.iter().map(|&d| dim_size(d)).collect()
    }

    /// Whether values are real numbers.
    pub fn is_real(&self) -> bool {
        matches!(self.base, Base::Real | Base::Shortreal)
    }

    /// Whether values are strings.
    pub fn is_string(&self) -> bool {
        self.base == Base::String
    }

    /// Integral types keep a bit vector value.
    pub fn is_integral(&self) -> bool {
        !self.is_real() && !self.is_string() && self.base != Base::Other
    }

    /// Whether this is an enum type itself, not an array over one.
    pub(crate) fn is_enum(&self) -> bool {
        self.base == Base::Enum
            && self.unpacked.is_empty()
            && self.elem_name.is_none()
            && self
                .enum_values
                .first()
                .is_some_and(|(_, v)| v.width() == self.width())
    }

    /// Whether a variable of the type starts with the defaults of structure
    /// members (LRM 7.2.2).
    pub(crate) fn has_defaults(&self) -> bool {
        !self.is_packed
            && self
                .members
                .iter()
                .any(|m| m.default.is_some() || m.ty.has_defaults())
    }

    /// The type without its unpacked dimensions.
    pub fn element(&self) -> Ty {
        let mut t = self.clone();
        t.unpacked.clear();
        t
    }

    /// Range of the outermost packed dimension, or `[width-1:0]`.
    pub fn msb_lsb(&self) -> (i64, i64) {
        match self.packed.first() {
            Some(&d) => d,
            None => (i64::from(self.width()) - 1, 0),
        }
    }

    /// Type text in the style of slang: `logic signed[7:0]`, `int`,
    /// `logic[3:0]$[0:2]`, or the typedef name, also `pkt_t[1:0]`.
    pub fn display(&self) -> String {
        let built = matches!(self.base, Base::Struct | Base::Union | Base::Enum);
        let mut s = match (&self.name, &self.elem_name) {
            (Some(n), _) => n.clone(),
            (None, Some(elem)) if built => {
                let mut s = elem.0.clone();
                for (l, r) in self.packed.iter().take(elem.1 as usize) {
                    s.push_str(&format!("[{l}:{r}]"));
                }
                s
            }
            _ => {
                let base = match self.base {
                    Base::Logic | Base::Struct | Base::Union | Base::Enum => "logic",
                    Base::Bit => "bit",
                    Base::Reg => "reg",
                    Base::Byte => "byte",
                    Base::Shortint => "shortint",
                    Base::Int => "int",
                    Base::Longint => "longint",
                    Base::Integer => "integer",
                    Base::Time => "time",
                    Base::Real => "real",
                    Base::Shortreal => "shortreal",
                    Base::String => "string",
                    Base::Other => "void",
                };
                let atom = matches!(
                    self.base,
                    Base::Byte
                        | Base::Shortint
                        | Base::Int
                        | Base::Longint
                        | Base::Integer
                        | Base::Time
                );
                let mut s = base.to_string();
                if atom {
                    let default_signed = !matches!(self.base, Base::Time);
                    if self.signed != default_signed {
                        s.push_str(if self.signed { " signed" } else { " unsigned" });
                    }
                } else if (self.signed && !self.is_real()) || self.elem_signs != 0 {
                    s.push_str(" signed");
                }
                if built && self.packed.is_empty() {
                    let w = self.width();
                    if w > 1 {
                        s.push_str(&format!("[{}:0]", w - 1));
                    }
                }
                for (l, r) in &self.packed {
                    s.push_str(&format!("[{l}:{r}]"));
                }
                s
            }
        };
        for (l, r) in &self.unpacked {
            s.push_str(&format!("$[{l}:{r}]"));
        }
        s
    }

    /// [`Ty::display`] with what it leaves out, so that different types have
    /// different keys.
    pub(crate) fn key(&self) -> String {
        let mut key = self.display();
        let composite = matches!(self.base, Base::Struct | Base::Union | Base::Enum);
        if self.name.is_none() && !composite && !self.resizable && self.elem_signs == 0 {
            return key;
        }
        let _ = write!(
            key,
            "<{:?} {} {:x} {} {:?} {:?} {} {} {} {} {:?}",
            self.base,
            self.signed,
            self.elem_signs,
            self.elem_width,
            self.packed,
            self.unpacked,
            self.four_state,
            self.resizable,
            self.is_packed,
            self.tag_width,
            self.origin.filter(|_| self.base == Base::Enum),
        );
        for (name, value) in self.enum_values.iter() {
            let _ = write!(key, " {name}={value}");
        }
        for m in self.members.iter() {
            let _ = write!(key, " {}@{}:{}", m.name, m.offset, m.ty.key());
            if let Some(default) = &m.default {
                let _ = write!(key, "={}", default.key());
            }
        }
        key.push('>');
        key
    }
}

/// A constant value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// Integral value.
    Logic(LogicVec),
    /// `real` value.
    Real(f64),
    /// `string` value.
    Str(String),
    /// Unpacked array, elements in declaration order.
    Array(Vec<Value>),
}

impl Value {
    /// Integral value as `i64`, when known and in range.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Logic(v) => v
                .to_i64()
                .or_else(|| v.to_u64().and_then(|u| i64::try_from(u).ok())),
            Value::Real(r) => Some(r.round() as i64),
            Value::Str(_) | Value::Array(_) => None,
        }
    }

    /// Text for dumps, following slang's integer formatting: 32-bit signed
    /// known values in plain decimal, others as sized literals in binary
    /// below 8 bits or with some bits x or z, decimal up to 32 bits and hex
    /// above.
    pub fn display(&self) -> String {
        match self {
            Value::Logic(v) => logic_text(v),
            Value::Real(r) => format!("{r}"),
            Value::Str(s) => quoted(s),
            Value::Array(v) => {
                let items: Vec<String> = v.iter().map(Value::display).collect();
                format!("[{}]", items.join(","))
            }
        }
    }

    /// [`Value::display`] without what it leaves out: x and z bits, the kind
    /// of a number and quotes in strings.
    pub(crate) fn key(&self) -> String {
        match self {
            Value::Logic(v) if !v.is_known() => v.to_string(),
            Value::Logic(v) => logic_text(v),
            Value::Real(r) => format!("{r:?}"),
            Value::Str(s) => format!("{s:?}"),
            Value::Array(v) => {
                let items: Vec<String> = v.iter().map(Value::key).collect();
                format!("[{}]", items.join(","))
            }
        }
    }
}

/// `s` as a string literal, with escape sequences where it needs them
/// (LRM 5.9.1). RTLIL reads them the same way.
pub fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_ascii_control() => out.push_str(&format!("\\{:03o}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// [`Value::display`] of an integral value.
pub fn logic_text(v: &LogicVec) -> String {
    let w = v.width();
    let s = if v.is_signed() { "s" } else { "" };
    if let Some(n) = v.to_u64() {
        if w == 32 && v.is_signed() {
            return n.to_string();
        }
        let mut out = w.to_string();
        out.push('\'');
        out.push_str(s);
        let digits = |bits: u32| {
            let top = n.checked_ilog2().unwrap_or(0) / bits;
            let digit = move |i| (n >> (i * bits)) as u32 & ((1 << bits) - 1);
            let digits = (0..=top).rev().map(digit);
            digits.filter_map(|d| char::from_digit(d, 16))
        };
        match w {
            0..=7 => out.push('b'),
            8..=32 => out.push('d'),
            _ => out.push('h'),
        }
        match w {
            0..=7 => out.extend(digits(1)),
            8..=32 => out.push_str(&n.to_string()),
            _ => out.extend(digits(4)),
        }
        return out;
    }
    if w < 8 || !v.is_known() {
        let dec = v.to_decimal_string();
        if w >= 8 && (dec == "x" || dec == "z") {
            return format!("{w}'{s}d{dec}");
        }
        let bits = v.to_binary_string();
        let mut digits = bits.trim_start_matches('0');
        // LRM 5.7.1: a leftmost x or z digit fills the bits above it.
        if digits.len() < bits.len() && !digits.starts_with('1') {
            digits = &bits[bits.len() - digits.len() - 1..];
        }
        return format!("{w}'{s}b{digits}");
    }
    if w > 32 {
        let hex = v.to_hex_string();
        return format!("{w}'{s}h{}", hex.trim_start_matches('0'));
    }
    let dec = v.to_decimal_string();
    if w == 32 && v.is_signed() {
        return dec;
    }
    match dec.strip_prefix('-') {
        Some(abs) => format!("-{w}'{s}d{abs}"),
        None => format!("{w}'{s}d{dec}"),
    }
}

#[cfg(test)]
mod tests {
    use verilox_const::Bit;

    use super::*;
    use crate::eval::literal_value;

    #[test]
    fn text_reads_back_as_the_same_bits() {
        let mut seed = 1u64;
        let mut next = |n: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) % n
        };
        for _ in 0..4000 {
            let width = 1 + next(80) as u32;
            let kinds = 1 + next(4);
            // Runs of equal bits, as whole digits of x and z differ.
            let mut bits = Vec::new();
            while bits.len() < width as usize {
                let bit = [Bit::Zero, Bit::X, Bit::Z, Bit::One][next(kinds) as usize];
                bits.resize(bits.len() + 1 + next(9) as usize, bit);
            }
            bits.truncate(width as usize);
            let v = LogicVec::from_bits(&bits).with_signed(next(2) == 1);
            let text = logic_text(&v);
            let (negative, literal) = match text.strip_prefix('-') {
                Some(t) => (true, t),
                None => (false, text.as_str()),
            };
            let (read, _) = literal_value(literal).unwrap();
            let read = if negative { read.neg() } else { read };
            assert_eq!(read.with_signed(v.is_signed()), v, "{text}");
        }
    }
}
