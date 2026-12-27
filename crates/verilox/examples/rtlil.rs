// SPDX-License-Identifier: Apache-2.0
//! Prints a design in RTLIL, which Yosys reads with `read_rtlil`.
//!
//! `cargo run -p verilox --example rtlil -- top design.sv [more.sv ...]`

use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mut sources = verilox::Sources::default();
    sources.tops.extend(args.next());
    sources.files = args.map(PathBuf::from).collect();
    let compiled = verilox::compile(&sources)?;
    let rtlil = verilox::codegen::emit_rtlil(&compiled.design);
    for d in compiled.diagnostics.iter().chain(&rtlil.diagnostics) {
        eprintln!("{}", d.render(&compiled.db));
    }
    if compiled.has_errors() || verilox::diag::has_errors(&rtlil.diagnostics) {
        return Err("the RTLIL is not complete".into());
    }
    print!("{}", rtlil.text);
    Ok(())
}
