// SPDX-License-Identifier: Apache-2.0
use std::path::PathBuf;

use verilox_const::{parse_literal, Base, LogicVec};
use verilox_diag::Code;
use verilox_hir::internal as ast;
use verilox_span::internal::read_file;
use verilox_span::Span;
use verilox_syntax::{SyntaxKind, SyntaxNode};

use crate::elab::Elab;
use crate::eval::bits_text;
use crate::ir::{Expr, ExprKind, Stmt};
use crate::lower::slice_expr;
use crate::scope::Env;
use crate::ty::Value;

/// The text of a string value, packed or not.
fn text_of(v: Value) -> Option<String> {
    match v {
        Value::Str(s) => Some(s),
        Value::Logic(l) => Some(bits_text(&l)),
        _ => None,
    }
}

/// An address or a word of a memory file (LRM 21.4.3).
enum Token<'t> {
    Address(&'t str),
    Word(&'t str),
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix("//") {
            rest = r.find('\n').map_or("", |k| &r[k..]);
            continue;
        }
        if let Some(r) = rest.strip_prefix("/*") {
            rest = r.find("*/").map_or("", |k| &r[k + 2..]);
            continue;
        }
        let comment = |k: usize| rest[k..].starts_with("//") || rest[k..].starts_with("/*");
        let end = rest
            .char_indices()
            .find(|&(k, c)| c.is_whitespace() || (k > 0 && comment(k)))
            .map_or(rest.len(), |(k, _)| k);
        if end == 0 {
            return out;
        }
        let word = &rest[..end];
        out.push(match word.strip_prefix('@') {
            Some(a) => Token::Address(a),
            None => Token::Word(word),
        });
        rest = &rest[end..];
    }
}

impl Elab<'_> {
    /// `$readmemh` or `$readmemb` with a constant file name, into a whole
    /// unpacked array: assignments of the words that the file gives. Relative
    /// names are found in the folder of the file the call is in.
    pub(crate) fn lower_readmem(&mut self, env: &Env, x: &SyntaxNode, span: Span) -> Option<Stmt> {
        let name = ast::first_text(x)?;
        let base = match name {
            "$readmemh" => Base::Hex,
            "$readmemb" => Base::Binary,
            _ => return None,
        };
        let list = ast::child(x, SyntaxKind::ArgList)?;
        let args: Vec<SyntaxNode> = list.children().flat_map(|a| ast::exprs(&a)).collect();
        let (file, mem) = (args.first()?, args.get(1)?);
        let file = text_of(self.try_const(env, file)?)?;
        let ty = self.expr_ty(env, mem)?;
        let [(left, right)] = ty.unpacked.as_slice() else {
            return None;
        };
        let (left, right) = (*left, *right);
        let width = ty.width();
        let (low, high) = (left.min(right), left.max(right));
        let mut at = |k: usize, dflt: i64| match args.get(k) {
            Some(e) => self.try_const(env, e).and_then(|v| v.as_i64()),
            None => Some(dflt),
        };
        let (start, finish) = (at(2, low)?, at(3, high)?);
        let mut path = PathBuf::from(&file);
        if path.is_relative() {
            if let Some(dir) = self.opts.files.get(&span.file).and_then(|p| p.parent()) {
                path = dir.join(path);
            }
        }
        let text = read_file(&path)
            .ok()
            .and_then(|t| String::from_utf8(t).ok());
        let text = match text {
            Some(t) => t,
            // Nothing reads it, as in `if (FILE != "") $readmemh(FILE, mem);`.
            None if !self.may_be_skipped() && self.is_dead(env, x) => {
                return Some(Stmt::Block(Vec::new()));
            }
            None => {
                let msg = format!("cannot read memory file '{file}'");
                self.diag(Code::ReadMem, Some(span), msg);
                return None;
            }
        };
        let size = u32::try_from(high.abs_diff(low)).ok()?.checked_add(1)?;
        let total = width.checked_mul(size)?;
        let mut contents = LogicVec::xs(total);
        let mut given = vec![false; size as usize];
        let step = if finish < start { -1 } else { 1 };
        let addresses = low.max(start.min(finish))..=high.min(start.max(finish));
        let mut address = start;
        for token in tokens(&text) {
            let word = match token {
                Token::Address(a) => {
                    let parsed = i64::from_str_radix(&a.replace('_', ""), 16);
                    match parsed {
                        Ok(n) if addresses.contains(&n) => address = n,
                        _ => {
                            let msg = format!(
                                "invalid or out of range address '@{a}' in memory file '{file}'"
                            );
                            self.diag(Code::ReadMem, Some(span), msg);
                            return None;
                        }
                    }
                    continue;
                }
                Token::Word(w) => w,
            };
            if !addresses.contains(&address) {
                break;
            }
            let Ok(value) = parse_literal(Some(width), false, base, word) else {
                let msg = format!("invalid word '{word}' in memory file '{file}'");
                self.diag(Code::ReadMem, Some(span), msg);
                return None;
            };
            // LRM 7.4.5: the leftmost element is in the highest bits.
            let place = u32::try_from((address - left).abs()).ok()?;
            let lsb = (size - 1 - place) * width;
            for i in 0..width {
                contents.set(lsb + i, value.value.get(i));
            }
            if let Some(g) = given.get_mut((size - 1 - place) as usize) {
                *g = true;
            }
            address += step;
        }
        let [target] = self.lower_lhs(env, mem, span).try_into().ok()?;
        // LRM 21.4: the other words keep what they hold.
        let mut out = Vec::new();
        let mut from = 0;
        for run in given.chunk_by(|a, b| a == b) {
            let (lsb, bits) = (from * width, run.len() as u32 * width);
            from += run.len() as u32;
            if run.first() != Some(&true) {
                continue;
            }
            out.push(Stmt::Assign {
                lhs: vec![slice_expr(&target, lsb, bits)],
                rhs: Expr {
                    kind: ExprKind::Const(contents.part_select(Some(lsb.into()), bits)),
                    width: bits,
                    signed: false,
                    span,
                },
                blocking: true,
                span,
            });
        }
        Some(match out.len() {
            1 => out.remove(0),
            _ => Stmt::Block(out),
        })
    }
}
