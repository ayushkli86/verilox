# Rust library

The `verilox` crate re-exports the stage crates (`syntax`, `hir`, `elab`,
`analysis`, `codegen`, `diag`, `span`) and adds `compile`, which runs
preprocessing, parsing and elaboration over a set of files:

```rust,ignore
let mut sources = verilox::Sources::default();
sources.files = vec!["design.sv".into()];
sources.tops = vec!["top".into()];
let compiled = verilox::compile(&sources)?;
for d in &compiled.diagnostics {
    eprintln!("{}", d.render(&compiled.db));
}
```

Option structs such as `Sources` start from `Default` and gain fields in
later releases, so set their fields one by one. `compile` fails with a
`CompileError` only when a file cannot be read; errors in the design are
diagnostics.

The files, then the libraries, are read in order as one compilation unit:
a macro defined in one is defined in those after it, so a file of defines
comes first. Other directives, such as `` `default_nettype``, apply to the
file they are in.

A module, interface, primitive or package that two source files define is
reported, and the last definition is used. A definition in a source file wins
over one in a library without a report.

`Sources::texts` takes source text that is not in a file, with the name that
diagnostics give it. A text named after a file is read in place of that file,
so an edit can be compiled before it is saved: where `files` or `libraries`
name the file, where a source includes it and where a library folder has it.
When nothing leads to the file, the text is one more source.
`Sources::read_file_list` adds what a file list for `-f`
of other tools names: sources, `+incdir+`, `+define+`, `-v` libraries, `-y`
library folders with `+libext+`, `-G` parameters, further lists and
environment variables. Other options in it are ignored.

`Sources::parameters` sets parameters from outside the design, as pairs of a
name and a constant expression: `WIDTH` is a parameter of the top modules, and
`u_core.g[1].DEPTH` one of an instance below them. The expression can use
packages, and the text of a string has its quotes, as in `"\"fast\""`. A name
that no top module has is an error.

A module, interface or package that no file defines is read from the file of
its name in `Sources::library_dirs`, with the ending `.v` or `.sv` unless
`Sources::library_extensions` names others.

`Compiled` holds the source database (for rendering diagnostics), the
elaborated `Design` and every diagnostic, and can be sent to other threads.
Its method `library` returns the definitions with their syntax trees, which
stay on the thread that asked for them. Index a `Design` with an `InstanceId`
for an instance, or walk them all with `Design::instances`; a `SignalId` names
an instance and the index of one of its signals. Both IDs are valid only for
the design that produced them.

`attributes` of an `Instance`, `Port` or `Signal` has the `(* ... *)`
attributes of its declaration with their values, and
`Instance::module_attributes` those of the module.
A parameter, dimension or generate condition can use a name or a function
that verilox does not evaluate, such as `$urandom`. `W-CONST-UNKNOWN` names it
there, and its bits are x, or 0 in a 2-state type. An x written in the source
is a value like any other and gives no message. A signal in such a place is
an error, `E-NOT-CONST`.

`Sources::expand` is on by default: the `Design` has every instance, and
equal ones share their lists. With it off, each module is elaborated once
for each set of parameter values, which keeps netlists with millions of
instances small. Such a module is an instance without a parent, and
`Instance::module` of the instances inside it names the module that holds
their children and processes. Everything else is as in the expanded design:
parameters, widths and connections, `emit_elaborated` and `emit_rtlil`, and
`process_drivers` for what the processes of one module drive. A module
whose names reach an instance above it is elaborated once more for each
different meaning they have. `analyze` needs the expanded design, as it
follows signals through ports.

Enums that grow as the language coverage does, and structs the library
fills in, are `#[non_exhaustive]`: match them with a `_` arm and read their
fields. See [Stability](stability.md) for what the API promises.

## Bits and cones

`SignalBits` is a range of bits of a signal. `SignalBits::find` turns a name
such as `top.r.state` or `top.q[7:4]` into one, with the declared members and
indices, and `name` gives the name back. The bit queries of `Dataflow` take
it: `drivers_of_bits`, `readers_of_bits`, `fan_in_bits`, `fan_out_bits`,
`path`, `with_constants` and `scan_chain`. See [Dataflow](dataflow.md) for
what each answers.

## Examples

These programs are in
[crates/verilox/examples](https://github.com/ranaumarnadeem/verilox/tree/main/crates/verilox/examples)
and run in a checkout of the repository. Each is a page of code to copy from.

`hierarchy` walks the instances and prints them with their parameters:

```sh
cargo run -p verilox --example hierarchy -- examples/blinker.sv
```

```text
blinker (blinker) LIMIT=9
  u_sync (sync2)
```

`drivers` finds a signal by name and prints what drives it and what it depends on:

```sh
cargo run -p verilox --example drivers -- status.next examples/status.sv
```

```text
status.next[2:0] <- (status.clear ? status.active : (status.flags | status.active))[2:0]
status.next[3] <- (status.test_mode ? 1'b1 : (status.clear ? status.active : (status.flags | status.active))[3])
depends on: status.clear, status.test_mode, status.irq, status.mask, status.flags
```

`lint` joins the diagnostics of `Compiled` with those of the dataflow:

```sh
cargo run -p verilox --example lint -- examples/timer.sv
```

```text
.../examples/timer.sv:14:21: warning[W-WIDTH-TRUNC]: assignment truncates 8-bit value to 6 bits
.../examples/timer.sv:17:3: warning[W-LATCH-INFERRED]: latch inferred for 'timer.busy'
```

`syntax` walks the syntax trees, which keep the whole text of a file, also what
elaboration drops. It prints the comments, except those in directives, in macro
calls and in text that `` `ifdef`` leaves out, whose tokens have other kinds.

```sh
cargo run -p verilox --example syntax -- examples/stream/producer.sv
```

```text
.../producer.sv:1: // producer.sv
.../producer.sv:13: // count the words that were taken
```

`edit` and `rtlil` are in [Writing Verilog](codegen.md).
