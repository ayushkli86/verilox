// SPDX-License-Identifier: Apache-2.0
//! The example of the README, which reads `blink.sv` in the current folder.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sources = verilox::Sources::default();
    sources.files = vec!["blink.sv".into()];
    let compiled = verilox::compile(&sources)?;
    for d in &compiled.diagnostics {
        eprintln!("{}", d.render(&compiled.db));
    }
    for id in compiled.design.preorder() {
        let inst = &compiled.design[id];
        println!("{} is a {}", inst.path, inst.definition);
    }
    let dataflow = compiled.dataflow();
    for fsm in verilox::analysis::state_machines(&compiled.design, &dataflow) {
        println!("a state machine with {} states", fsm.states.len());
    }
    println!("{} registers", dataflow.registers.len());
    Ok(())
}
