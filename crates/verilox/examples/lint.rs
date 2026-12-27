// SPDX-License-Identifier: Apache-2.0
//! Prints what reading a design and analyzing its logic finds.
//!
//! `cargo run -p verilox --example lint -- design.sv [more.sv ...]`

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use verilox::diag::Severity;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut sources = verilox::Sources::default();
    sources.files = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let compiled = verilox::compile(&sources)?;
    let mut findings = compiled.diagnostics.clone();
    if !compiled.has_errors() {
        findings.extend(compiled.dataflow().diagnostics);
    }
    for d in &findings {
        println!("{}", d.render(&compiled.db));
    }
    let clean = findings.iter().all(|d| d.severity() == Severity::Note);
    Ok(ExitCode::from(u8::from(!clean)))
}
