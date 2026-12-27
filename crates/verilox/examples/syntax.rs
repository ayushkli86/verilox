// SPDX-License-Identifier: Apache-2.0
//! Prints the comments with their places, from the syntax trees. Those in
//! directives, macro calls and text that `ifdef` leaves out are not tokens of
//! their own there.
//!
//! `cargo run -p verilox --example syntax -- design.sv [more.sv ...]`

use std::error::Error;
use std::path::PathBuf;

use verilox::syntax::{SyntaxElement, SyntaxKind};

fn main() -> Result<(), Box<dyn Error>> {
    let mut sources = verilox::Sources::default();
    sources.files = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let compiled = verilox::compile(&sources)?;
    let library = compiled.library();
    for unit in &library.units {
        let tokens = unit.root.descendants_with_tokens();
        for token in tokens.filter_map(SyntaxElement::into_token) {
            if matches!(
                token.kind(),
                SyntaxKind::LineComment | SyntaxKind::BlockComment
            ) {
                let span = library
                    .token_span(&token)
                    .ok_or("a comment without a place")?;
                let line = compiled.db.line_col(span).line;
                println!(
                    "{}:{line}: {}",
                    compiled.db.file(span.file).name(),
                    token.text()
                );
            }
        }
    }
    Ok(())
}
