// SPDX-License-Identifier: Apache-2.0
use std::collections::{HashMap, HashSet, VecDeque};

use verilox_hir::internal as ast;
use verilox_syntax::{Parse, SyntaxKind, SyntaxNode};

/// Follows the names that a design uses to those that no file defines.
#[derive(Default)]
pub(crate) struct Needed {
    /// Names used by each definition of a library that nothing used so far.
    unused: HashMap<String, Vec<String>>,
    defined: HashSet<String>,
    /// Names, with whether something uses them.
    seen: HashMap<String, bool>,
    waiting: VecDeque<String>,
}

impl Needed {
    pub fn add(&mut self, tree: &Parse, library: bool) {
        for node in tree.syntax().children() {
            let used = used(&node);
            let name = match node.kind() {
                SyntaxKind::ModuleDecl
                | SyntaxKind::InterfaceDecl
                | SyntaxKind::PrimitiveDecl
                | SyntaxKind::PackageDecl => ast::name_of(&node),
                _ => None,
            };
            let Some(name) = name else {
                self.waiting.extend(used);
                continue;
            };
            let first = self.defined.insert(name.clone());
            if !library {
                self.seen.entry(name).or_default();
                self.waiting.extend(used);
            } else if first && self.seen.contains_key(&name) {
                self.waiting.extend(used);
            } else if first {
                self.unused.insert(name, used);
            }
        }
    }

    pub fn want(&mut self, names: &[String]) {
        self.waiting.extend(names.iter().cloned());
    }

    /// The next name without a definition; each comes once.
    pub fn next(&mut self) -> Option<String> {
        while let Some(name) = self.waiting.pop_front() {
            if self.seen.insert(name.clone(), true).is_some() {
                continue;
            }
            match self.unused.remove(&name) {
                Some(used) => self.waiting.extend(used),
                None if self.defined.contains(&name) => {}
                None => return Some(name),
            }
        }
        None
    }

    pub fn used(&self) -> impl Iterator<Item = &String> {
        self.seen.iter().filter(|s| *s.1).map(|s| s.0)
    }
}

/// Names of modules, interfaces and packages that `node` uses. The type of a
/// port without a direction counts, as it may be an interface.
fn used(node: &SyntaxNode) -> Vec<String> {
    use SyntaxKind::*;
    let type_name = |n: &SyntaxNode| {
        let name = ast::child(n, SyntaxKind::TypeName)?;
        ast::path_segments(&name).pop()
    };
    let mut out = Vec::new();
    for n in node.descendants() {
        out.extend(match n.kind() {
            Instantiation => type_name(&n),
            ImportItem => ast::name_of(&n),
            InterfacePortType if !ast::has_token(&n, KwInterface) => ast::name_of(&n),
            ScopedName => ast::segments(&n).next().map(str::to_string),
            AnsiPort => {
                let ty = ast::child(&n, DataType);
                let directions = [KwInput, KwOutput, KwInout, KwRef];
                let ty = ty.filter(|_| !directions.iter().any(|&d| ast::has_token(&n, d)));
                ty.and_then(|t| type_name(&t))
            }
            DataDecl if declares_port(&n) => ast::child(&n, DataType).and_then(|t| type_name(&t)),
            _ => None,
        });
    }
    out
}

/// Whether a declaration names a port of the list `(a, b)` that has no
/// direction, as an interface port does.
fn declares_port(decl: &SyntaxNode) -> bool {
    let declares = |d: &SyntaxNode, name: &str| {
        ast::children(d, SyntaxKind::Declarator).any(|x| ast::name_of(&x).as_deref() == Some(name))
    };
    let Some(module) = decl.parent() else {
        return false;
    };
    let Some(list) = ast::child(&module, SyntaxKind::NonAnsiPortList) else {
        return false;
    };
    let ports = list.descendants().filter_map(|p| ast::name_text(&p));
    ports.into_iter().any(|name| {
        let mut directed = ast::children(&module, SyntaxKind::PortDecl);
        declares(decl, &name) && !directed.any(|d| declares(&d, &name))
    })
}
