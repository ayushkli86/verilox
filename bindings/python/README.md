# verilox for Python

Verilog and SystemVerilog parser, elaborator and dataflow analyzer for
Python.

verilox reads synthesizable RTL or a gate-level netlist and answers
questions about the design: module hierarchy, resolved parameters, signal
widths, drivers, registers and state machines. It also edits source files
without touching their formatting, and writes designs back out as Verilog
or as RTLIL for Yosys.
It is written in Rust, needs no external tools such as Icarus Verilog, and
is a modern alternative to Pyverilog that reads SystemVerilog.

## Install

```sh
pip install verilox==0.0.2
```

Python 3.10 or newer, with wheels for Linux (x86-64, arm64), macOS (Intel,
Apple silicon) and Windows (x86-64). The 0.0 releases are previews, and each
may change the API, so pin one as above.

## Examples

The examples use this design. Save it as `blink.sv`:

```systemverilog
// blink.sv
module blink (input logic clk, rst_n, start, output logic led);
  typedef enum logic {IDLE, RUN} state_t;
  state_t     state;
  logic [2:0] count;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      state <= IDLE;
      count <= '0;
    end else if (state == IDLE) begin
      if (start) state <= RUN;
    end else begin
      count <= count + 1'b1;
      if (count == 7) state <= IDLE;
    end

  assign led = (state == RUN);
endmodule
```

Compile it and walk its hierarchy. What is wrong with the source is
in `diagnostics`; only an unreadable file raises an exception:

```python
import verilox

design = verilox.compile(["blink.sv"], top=["blink"])
for d in design.diagnostics:
    print(d)
for inst in design.instances():
    print(inst.path, "is a", inst.definition)
    for sig in inst.signals:
        print(" ", sig.name, sig.type, sig.width)
```

```text
blink is a blink
  clk logic 1
  rst_n logic 1
  start logic 1
  led logic 1
  state blink.state_t 1
  count logic[2:0] 3
```

Find what drives a signal, the registers and the state machines:

```python
dataflow = design.dataflow()
for driver in dataflow.drivers("blink.led"):
    print(driver.signal, "=", driver.value, "in line", driver.location.line)
for reg in dataflow.registers():
    print(reg.signal, reg.width, reg.clock, reg.async_reset)
for fsm in dataflow.state_machines():
    for t in fsm.transitions:
        print(fsm.signal, t.source, "->", t.target, t.when)
```

```text
blink.led = (blink.state == 1'b1) in line 18
blink.state 1 blink.clk ('!blink.rst_n', "1'b0")
blink.count 3 blink.clk ('!blink.rst_n', "3'b0")
blink.state IDLE -> RUN ['blink.start']
blink.state RUN -> IDLE ['(blink.count == 7)']
```

Follow single bits, find the way between two signals, and fix inputs to see one
mode of the design:

```python
print(dataflow.fan_in("blink.count[0]", bits=True))
for step in dataflow.path("blink.start", "blink.led", registers=True):
    print(step.kind, step.signal)
idle = dataflow.with_constants({"blink.start": 0, "blink.state": 0})
print(idle.drivers("blink.led")[0].value)
```

```text
['blink.rst_n', 'blink.state', 'blink.count[0]']
register blink.state
comb blink.led
1'b0
```

Take a value apart. `expr` is the value as a tree:

```python
expr = dataflow.drivers("blink.led")[0].expr
print(expr.kind, expr.operator, [str(e) for e in expr.operands])
```

```text
operator == ['blink.state', "1'b1"]
```

Edit the source and keep its formatting. `finish` gives the new text of each
file and writes nothing:

```python
rewriter = verilox.Rewriter(design)
rewriter.rename("blink", "led", "light")
for path, text in rewriter.finish():
    print(text)
```

```text
...
module blink (input logic clk, rst_n, start, output logic light);
...
  assign light = (state == RUN);
endmodule
...
```

A file that is not UTF-8 is not changed: `finish` raises `ValueError`.

Write the design with parameters applied and generate blocks unrolled, or as
RTLIL for Yosys. What has no form there is written as x and reported:

```python
print(design.emit_elaborated().text)
rtlil = design.emit_rtlil()
print(rtlil.diagnostics)
with open("blink.il", "w") as file:
    file.write(rtlil.text)
```

```text
module blink (input logic clk, input logic rst_n, input logic start, output logic led);
...
[]
```

`compile` also takes `texts` for source that is not in a file, `file_lists` as
other tools read them with `-f`, `parameters` for the top module and what is
below it, such as `{"WIDTH": 16, "u_core.DEPTH": 4}`, `libraries`,
`library_dirs`, `include_dirs`, `defines` and `blackbox_unknown`, for netlists
whose cells are not defined.

## Documentation

- [Your first design in ten minutes](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/tutorial.md):
  a tutorial
- Recipes, with
  [scripts](https://github.com/ranaumarnadeem/verilox/tree/main/bindings/python/examples)
  to copy:
  [list modules, ports and connections](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/hierarchy.md),
  [find out where a bit gets its value](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/trace.md),
  [check code in continuous integration](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/lint-ci.md),
  [change code with a script](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/edit.md),
  [review clocks, resets and crossings](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/clocks.md),
  [work with a gate-level netlist](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/recipes/netlist.md)
- [Is verilox the right tool?](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/choosing.md),
  and what to do when something does not work
- [Names, paths and results](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/names.md):
  how to write the name of a signal and read a value
- [Coming from Pyverilog](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/pyverilog.md):
  each Pyverilog call and what replaces it
- [API stub](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/python/verilox/__init__.pyi):
  every class and function, with types. `help(verilox)` shows the same text
- [Dataflow](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/dataflow.md),
  [JSON output](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/json.md),
  [Diagnostics](https://github.com/ranaumarnadeem/verilox/blob/main/docs/diagnostics.md) and
  [Stability](https://github.com/ranaumarnadeem/verilox/blob/main/docs/src/stability.md)
- Rust crate: <https://crates.io/crates/verilox>

The names declared in the type stub are the API; other names, and names
that start with an underscore, are private.

Every object can be used from any thread. `compile`, `dataflow`, the
rewriter, the queries that follow signals through the design and the methods
that return a whole design as text release the GIL, so a thread pool
compiles several designs at the same time.

## Build from a checkout

```sh
cd bindings/python
maturin develop --release
python -m unittest discover tests
```

Licensed under the Apache License, Version 2.0.
