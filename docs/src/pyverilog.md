# Coming from Pyverilog

verilox does what Pyverilog's parser, dataflow analyzer, control-flow analyzer
and code generator do, and reads SystemVerilog as well. This page first says
what works in another way, then which call replaces which.

## What is different

- **Instances instead of syntax nodes.** Pyverilog gives you the tree of the
  source, and a script walks `ModuleDef`, `InstanceList` and `Assign` nodes.
  verilox gives you the elaborated design: instances with their parameters
  worked out, signals with their widths, and what drives them. Generate loops
  are already unrolled. The [syntax tree](syntax.md) is there as well.
- **A list instead of `ParseError`.** `compile` raises `OSError` when a file
  cannot be read. Everything that is wrong with the design is in
  `design.diagnostics`, and the rest of the design is still there.
- **Paths as text instead of scope chains.** A signal is `"top.u_fifo.count"`,
  and bits of it are `"top.u_fifo.count[1:0]"`. [Names, paths and
  results](names.md) has all forms.
- **Values without temporaries.** Pyverilog names a temporary that was
  assigned earlier in the same block as a source. verilox puts its value in.
- **Constants applied.** Parameters are replaced by their values, and branches
  that a parameter turns off are gone. Pyverilog keeps them as dependencies.
- **Edits instead of new code.** Pyverilog changes the tree and writes the
  source again, without comments and layout. verilox changes the text of the
  source.
- **Language and speed.** Pyverilog cannot read the released PicoRV32: spaces
  between the base and the digits of a number, attributes and an `assert`
  macro stop it. On an adapted copy, its dataflow takes tens of seconds to
  minutes, and verilox takes well under a second.

## Which call replaces which

| Pyverilog | verilox |
|---|---|
| `parse(files)` | `verilox.compile(files)` |
| `VerilogDataflowAnalyzer(files, top).generate()` | `verilox.compile(files, top=[top]).dataflow()` |
| `getTerms()` | `design.instances()`, then the `signals` of each |
| `getBinddict()` | `dataflow.drivers(path)` for each signal; `reads` has the signals in the value |
| The `tree` of a bind | `driver.expr` |
| Walking `ModuleDef` and `InstanceList` nodes | `verilox.compile(files, expand=False)`, then `instances()` and `connections` |
| Walking `Assign` and `Always` nodes | the `drivers` of each instance |
| `VerilogDataflowOptimizer`, or a parameter replaced by its value | nothing to do: values are folded, and `emit_elaborated()` writes parameters as constants |
| `VerilogControlflowAnalyzer` | `dataflow.state_machines()` |
| The conditions under which a signal changes | `Register.enables` and `Transition.when` |
| `VerilogGraphGenerator`, the graph of one signal | the script [cone_dot.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/cone_dot.py), see [Find out where a bit gets its value](recipes/trace.md) |
| Renaming identifiers in the tree | `verilox.Rewriter(design).rename(module, old, new)` |
| Other changes to the tree | `replace(node, text)`, `insert`, `add_port` and `remove_port` of the same `Rewriter` |
| `ASTCodeGenerator().visit(ast)` | `design.emit()`, or `design.emit_elaborated().text` |
| Walking other nodes, or a visitor for every node | `design.syntax()`, then `walk` of each root, see [Syntax tree](syntax.md) |
| Building a module from tree nodes | no counterpart: write its text, and compile it with `texts` or add it with `insert` or `replace` |
| `VerilogLexer` | `tokens()` of the roots of `design.syntax()` |

## In code

The examples use `blinker.sv` from the [tutorial](tutorial.md).

```python
import verilox

design = verilox.compile(["blinker.sv"], top=["blinker"])
for d in design.diagnostics:
    print(d)
```

The usual loop over terms and binds becomes a loop over signals and their
drivers. Input ports have a driver of origin `input`, which the bind
dictionary leaves out:

```python
dataflow = design.dataflow()
for inst in design.instances():
    for sig in inst.signals:
        for drv in dataflow.drivers(sig.path):
            if drv.origin != "input":
                print(sig.path, [sig.width], drv.kind, drv.value[:60])
```

```text
blinker.led [1] comb (blinker.state == 2'b10)
blinker.error [1] latch (((blinker.state == 2'b1) && !blinker.pressed) ? 1'b1 : hold
blinker.state [2] register (!blinker.rst_n ? 2'b0 : blinker.next)
blinker.next [2] comb ((blinker.state == 2'b0) ? (blinker.pressed ? 2'b1 : 2'b0) :
blinker.count [4] register (!blinker.rst_n ? 4'b0 : ((blinker.state == 2'b1) ? (blinker
blinker.pressed [1] comb blinker.u_sync.q
blinker.u_sync.clk [1] comb blinker.clk
blinker.u_sync.d [1] comb blinker.button
blinker.u_sync.q [1] register blinker.u_sync.meta
blinker.u_sync.meta [1] register blinker.u_sync.d
```

Registers and state machines:

```python
for reg in dataflow.registers():
    print(reg.signal, reg.clock, reg.edge, reg.async_reset)
for fsm in dataflow.state_machines():
    for t in fsm.transitions:
        print(fsm.signal, t.source, "->", t.target, t.when)
```

```text
blinker.state blinker.clk posedge ('!blinker.rst_n', "2'b0")
blinker.count blinker.clk posedge ('!blinker.rst_n', "4'b0")
blinker.u_sync.q blinker.u_sync.clk posedge None
blinker.u_sync.meta blinker.u_sync.clk posedge None
blinker.state OFF -> WAIT ['blinker.pressed']
blinker.state WAIT -> ON ['(blinker.count == 9)']
blinker.state ON -> OFF ['!blinker.pressed']
```

Scripts for netlists often walk modules rather than instances. `expand=False`
gives that view: each module once for each set of parameter values, with the
instances in it, what their pins connect to and what its assignments and
`always` blocks drive:

```python
netlist = verilox.compile(["blinker.sv"], top=["blinker"], expand=False)
for inst in netlist.instances():
    if inst.parent is None:
        print(f"module {inst.path}: {len(inst.ports)} ports, {len(inst.drivers)} drivers")
    else:
        pins = ", ".join(f"{c.port}={c.value}" for c in inst.connections)
        print(f"  {inst.name}: {inst.module or inst.definition} ({pins})")
```

```text
module blinker: 5 ports, 5 drivers
  u_sync: sync2 (clk=blinker.clk, d=blinker.button, q=blinker.pressed)
module sync2: 3 ports, 2 drivers
```

`inst.module` is the path of the module that an instance refers to. It is
`None` for black boxes, which are in no source file. A module whose names
reach an instance above it appears once more for each different meaning they
have. This view has no dataflow, which follows signals through ports.
The value of an interface port is the path of the interface instance, with the
modport when one is named: `top.bus.slave`.

An edit gives back the changed files, and new code is text:

```python
rewriter = verilox.Rewriter(design)
rewriter.rename("blinker", "count", "ticks")
rewriter.add_port("blinker", "output", "logic", "idle")
rewriter.insert("blinker", "assign idle = state == OFF;")
for path, text in rewriter.finish():
    print(text)
```

```text
...
  output logic error,
  output logic idle
);
...
      ticks <= (state == WAIT) ? ticks + 1'b1 : '0;
...
  assign idle = state == OFF;
endmodule
...
```

## In Rust

| Pyverilog | verilox |
|---|---|
| `parse(files)` | `verilox::compile`, and `Compiled::library` for the tree |
| `VerilogDataflowAnalyzer(files, top).generate()` | `verilox::compile`, then `Compiled::dataflow` |
| `getBinddict()` | `Dataflow::drivers_of` |
| `getTerms()` | `signals` of each instance in the `Design` |
| `VerilogControlflowAnalyzer` | `analysis::state_machines` |
| `ASTCodeGenerator().visit(ast)` | `codegen::emit` or `codegen::emit_elaborated` |
| Editing the tree | `rewrite::Rewriter` |

`scripts/compare_pyverilog_dataflow.py` in the repository runs both tools on
the same file and lists the signals whose sources differ.
