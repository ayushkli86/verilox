// SPDX-License-Identifier: Apache-2.0
use std::collections::{HashMap, HashSet};

use verilox_span::FileId;
use verilox_syntax::{EventKind, Preprocessed};

/// Whether a text in place of a file that no argument names is a source, or a
/// part that others read: a header or a file of a library folder. Only reading
/// the others shows which, so they are read without it first.
#[derive(Default)]
pub(crate) struct Texts(HashMap<FileId, Role>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Source,
    Part,
    /// A source for good: nothing read it as a part.
    Unused,
}

impl Texts {
    pub fn is_source(&self, text: FileId) -> bool {
        matches!(self.0.get(&text), Some(Role::Source | Role::Unused))
    }

    /// Whether what `files` read and the library files they `ask` for agree
    /// with the roles of `texts`. If not, the roles change, each at most three
    /// times, and everything is read again.
    pub fn settled(
        &mut self,
        texts: &[FileId],
        files: &[(FileId, bool)],
        pps: &[Preprocessed],
        ask: &[FileId],
    ) -> bool {
        let mut settled = true;
        let mut part = |roles: &mut HashMap<FileId, Role>, file: FileId| {
            if roles.get(&file) == Some(&Role::Source) {
                roles.insert(file, Role::Part);
                settled = false;
            }
        };
        let mut used: HashSet<FileId> = files.iter().map(|f| f.0).collect();
        for (&(file, library), pp) in files.iter().zip(pps) {
            if !library && self.0.get(&file) == Some(&Role::Part) {
                continue;
            }
            for event in &pp.events {
                if let EventKind::Include(included) = event.kind {
                    used.insert(included);
                    part(&mut self.0, included);
                }
            }
        }
        for &file in ask {
            part(&mut self.0, file);
        }
        for text in texts.iter().filter(|t| !used.contains(t)) {
            let role = match self.0.get(text) {
                None => Role::Source,
                Some(Role::Part) => Role::Unused,
                Some(Role::Source | Role::Unused) => continue,
            };
            self.0.insert(*text, role);
            settled = false;
        }
        settled
    }
}
