# Find out where a bit gets its value

This page is for debugging a signal: what drives it, what it depends on, and
how a value gets from one place to another. The example collects interrupts:

```systemverilog
// status.sv
module mask_irq (input logic [3:0] irq, mask, output logic [3:0] active);
  assign active = irq & ~mask;
endmodule

module status (
  input  logic       clk, rst_n, clear, test_mode,
  input  logic [3:0] irq, mask,
  output logic [3:0] flags,
  output logic       alarm
);
  logic [3:0] active, next;

  mask_irq u_mask (.irq, .mask, .active);

  always_comb begin
    next = flags | active;
    if (clear) next = active;
    if (test_mode) next[3] = 1'b1;
  end

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) flags <= '0;
    else flags <= next;

  assign alarm = |flags[3:2];
endmodule
```

## What drives it

`drivers` takes a signal or some of its bits:

```python
import verilox

design = verilox.compile(["status.sv"], top=["status"])
dataflow = design.dataflow()
for driver in dataflow.drivers("status.next[3]"):
    print("line", driver.location.line, driver.signal)
    print(driver.value)
```

```text
line 16 status.next[3]
(status.test_mode ? 1'b1 : (status.clear ? status.active : (status.flags | status.active))[3])
```

The three assignments of the block are one value now, so you see what bit 3
gets in each case. The other bits have a driver of their own, as `test_mode`
does not change them.

## What it depends on

`fan_in` follows the logic back to top-level inputs and registers, through the
modules on the way:

```python
print(dataflow.fan_in("status.next[1]"))
print(dataflow.fan_in("status.next[1]", bits=True))
print(dataflow.fan_in("status.next[1]", bits=True, stop=["status.active"]))
```

```text
['status.clear', 'status.irq', 'status.mask', 'status.flags']
['status.clear', 'status.irq[1]', 'status.mask[1]', 'status.flags[1]']
['status.clear', 'status.flags[1]', 'status.active[1]']
```

The second call names the bits. The third one stops at a signal that you know
already. `fan_out` goes the other way:

```python
print(dataflow.fan_out("status.mask[2]", bits=True))
```

```text
['status.flags[2]']
```

## How a value gets there

`path` gives the drivers on a shortest way from one signal to another:

```python
for step in dataflow.path("status.irq", "status.alarm", registers=True):
    print(step.kind, step.signal, "=", step.value)
```

```text
comb status.u_mask.irq = status.irq
comb status.u_mask.active = (status.u_mask.irq & ~status.u_mask.mask)
comb status.active = status.u_mask.active
comb status.next[2:0] = (status.clear ? status.active : (status.flags | status.active))[2:0]
register status.flags = (!status.rst_n ? 4'b0 : status.next)
comb status.alarm = |status.flags[3:2]
```

Leave out `registers=True` to ask for a path without registers. The answer is
`None` here. A path may still end at a register, such as `status.flags`.

## In one mode of the design

`with_constants` gives inputs a fixed value and removes what cannot happen
then:

```python
normal = dataflow.with_constants({"status.test_mode": 0, "status.clear": 0})
for driver in normal.drivers("status.next"):
    print(driver.signal, "=", driver.value)
print(normal.fan_in("status.next"))
```

```text
status.next[2:0] = (status.flags | status.active)[2:0]
status.next[3] = (status.flags | status.active)[3]
['status.irq', 'status.mask', 'status.flags']
```

## Draw it

[cone_dot.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/cone_dot.py)
prints the logic in front of one signal as a graph, back to the inputs and
registers, which are boxes. A signal of which only some bits matter appears
with these bits. `dot -Tsvg` from Graphviz turns the graph into a picture.
`dataflow.to_dot()` does this for the whole design.

```sh
python cone_dot.py status.next status.sv
```

```text
digraph {
  rankdir=LR;
  "status.clear" [shape=box];
  "status.flags" [shape=box];
  "status.irq" [shape=box];
  "status.mask" [shape=box];
  "status.test_mode" [shape=box];
  "status.active" -> "status.next";
  "status.clear" -> "status.next";
  "status.flags" -> "status.next";
  "status.test_mode" -> "status.next";
  "status.u_mask.active" -> "status.active";
  "status.u_mask.irq" -> "status.u_mask.active";
  "status.u_mask.mask" -> "status.u_mask.active";
  "status.mask" -> "status.u_mask.mask";
  "status.irq" -> "status.u_mask.irq";
}
```

## Work with the value in a program

`driver.expr` is the value as a tree. Each node has a `kind`, `operands` and,
for a signal, a `path`. This counts the kinds:

```python
from collections import Counter

value = dataflow.drivers("status.next[3]")[0].expr
seen, waiting = {value}, [value]
while waiting:
    new = set(waiting.pop().operands) - seen
    seen |= new
    waiting += new
print(sorted(Counter(node.kind for node in seen).items()))
```

```text
[('conditional', 2), ('constant', 1), ('operator', 1), ('signal', 4), ('slice', 1)]
```

Keep the nodes you have seen in a set or a dictionary, as here. A value can
use one part many times, and without the set the program would visit it every
time.

[features.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/features.py)
goes on through the drivers of the signals it meets. It prints a table with a
row for each register, for example as input for statistics. The last two
columns count signals:

```sh
python features.py status.sv
```

```text
register,bits,operators,levels,fan-in,fan-out
status.flags,4,5,5,6,2
```

[Dataflow](../dataflow.md) has the rules for values, cones and paths.
