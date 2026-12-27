// SPDX-License-Identifier: Apache-2.0
//! Renames a signal, port or parameter of a module and prints the lines that
//! change. The new files are compiled before anything would be saved.
//!
//! `cargo run -p verilox --example edit -- module old new design.sv [more.sv ...]`

use std::error::Error;
use std::path::PathBuf;

use verilox::rewrite::Rewriter;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut name = || {
        args.next()
            .ok_or("usage: edit <module> <old> <new> <files...>")
    };
    let (module, old, new) = (name()?, name()?, name()?);
    let mut sources = verilox::Sources::default();
    sources.files = args.map(PathBuf::from).collect();
    let compiled = verilox::compile(&sources)?;

    let mut rewriter = Rewriter::new();
    rewriter.rename(&compiled, &module, &old, &new)?;
    let edited = rewriter.finish(&compiled)?;

    let texts = edited
        .iter()
        .map(|(path, text)| (path.to_string_lossy().into(), text.clone()));
    sources.texts = texts.collect();
    if verilox::compile(&sources)?.has_errors() {
        return Err("the edited design has errors".into());
    }
    for (path, text) in &edited {
        let before = std::fs::read_to_string(path)?;
        for (number, (old, new)) in (1..).zip(before.lines().zip(text.lines())) {
            if old != new {
                println!("line {number}: {}", new.trim());
            }
        }
    }
    Ok(())
}
