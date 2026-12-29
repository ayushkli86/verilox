// SPDX-License-Identifier: Apache-2.0
//! Prints a netlist as Verilog, after a comment with the number of its cells.

use std::collections::BTreeMap;

use verilox::netlist::Cell;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sources = verilox::Sources::default();
    sources.files = std::env::args().skip(1).map(Into::into).collect();
    sources.blackbox_unknown = true;
    let netlist = verilox::compile(&sources)?.netlist()?;
    let mut cells = BTreeMap::new();
    for (_, module) in netlist.modules() {
        for (_, instance) in module.instances() {
            let name = match &instance.cell {
                Cell::Module(id) => netlist[*id].name.clone(),
                Cell::Undefined(name) => name.clone(),
                _ => continue,
            };
            *cells.entry(name).or_insert(0) += 1;
        }
    }
    for (cell, count) in &cells {
        println!("// {count} {cell}");
    }
    print!("{}", netlist.verilog());
    Ok(())
}
