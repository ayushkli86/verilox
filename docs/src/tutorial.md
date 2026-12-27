# Your first design in ten minutes

You read a small design, let verilox find a mistake in it, correct it and look
at the result from a few sides. You need Python 3.10 or newer and some
Verilog.

## 1. Install verilox and save the design

```sh
pip install verilox
```

Save this as `blinker.sv`. A button starts a counter, and the LED is on from
the moment the counter reaches `LIMIT` until the button is released:

```systemverilog
// blinker.sv
module sync2 (input logic clk, input logic d, output logic q);
  logic meta;
  always_ff @(posedge clk) begin
    meta <= d;
    q    <= meta;
  end
endmodule

module blinker #(parameter int LIMIT = 9) (
  input  logic clk,
  input  logic rst_n,
  input  logic button,
  output logic led,
  output logic error
);
  typedef enum logic [1:0] {OFF, WAIT, ON} state_t;
  state_t state, next;
  logic [$clog2(LIMIT + 1)-1:0] count;
  logic pressed;

  sync2 u_sync (.clk, .d(button), .q(pressed));

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      state <= OFF;
      count <= '0;
    end else begin
      state <= next;
      count <= (state == WAIT) ? count + 1'b1 : '0;
    end

  always_comb
    case (state)
      OFF:     next = pressed ? WAIT : OFF;
      WAIT:    next = count == LIMIT ? ON : WAIT;
      ON:      next = pressed ? ON : OFF;
      default: next = OFF;
    endcase

  always_comb begin
    led = (state == ON);
    if (state == WAIT && !pressed) error = 1'b1;
  end
endmodule
```

Start `python` in the same folder, or open a notebook there, and run the
following blocks one after the other. Below each one is what it prints.

## 2. Read it

```python
import verilox

design = verilox.compile(["blinker.sv"], top=["blinker"])
print(design.diagnostics)
```

```text
[]
```

`compile` takes a list of files and the names of the top modules. The empty
list says that the code has no errors. A mistake in the code raises no
exception: it is an entry in this list.

## 3. Look at the instances

```python
for inst in design.instances():
    print(inst.path, "is a", inst.definition, inst.parameters)
```

```text
blinker is a blinker {'LIMIT': '9'}
blinker.u_sync is a sync2 {}
```

Every name in verilox is a path like these. It starts at the top module. Ask
for the counter:

```python
count = design.signal("blinker.count")
print(count.type, count.width)
```

```text
logic[3:0] 4
```

The source has `[$clog2(LIMIT + 1)-1:0]`. verilox has worked that out for a
`LIMIT` of 9.

## 4. Find the mistake

The dataflow analysis finds what drives each signal. It also reports mistakes
that a syntax check cannot see:

```python
dataflow = design.dataflow()
for d in dataflow.diagnostics:
    print(d.code, "in line", d.line, "-", d.message)
```

```text
W-LATCH-INFERRED in line 41 - latch inferred for 'blinker.error'
```

`error` gets a value only when the condition of the `if` holds. Otherwise it
has to keep the old one, and the circuit would need a latch for that. Give
`error` a value first. Change the last block of `blinker.sv` to:

```systemverilog
  always_comb begin
    led = (state == ON);
    error = 1'b0;
    if (state == WAIT && !pressed) error = 1'b1;
  end
```

Save the file and read it again:

```python
design = verilox.compile(["blinker.sv"], top=["blinker"])
dataflow = design.dataflow()
print(dataflow.diagnostics)
```

```text
[]
```

## 5. List the registers

```python
for reg in dataflow.registers():
    print(f"{reg.signal}: {reg.width} bit, reset {reg.async_reset}")
```

```text
blinker.state: 2 bit, reset ('!blinker.rst_n', "2'b0")
blinker.count: 4 bit, reset ('!blinker.rst_n', "4'b0")
blinker.u_sync.q: 1 bit, reset None
blinker.u_sync.meta: 1 bit, reset None
```

A reset is a condition and the value that the register gets while it holds.
The two flip-flops of the synchronizer have none.

## 6. See the state machine

```python
for fsm in dataflow.state_machines():
    print(fsm.signal, "starts in", fsm.reset)
    for t in fsm.transitions:
        print(t.source, "->", t.target, "when", " and ".join(t.when))
```

```text
blinker.state starts in OFF
OFF -> WAIT when blinker.pressed
WAIT -> ON when (blinker.count == 9)
ON -> OFF when !blinker.pressed
```

Compare it with the `case` in the source. You did not tell verilox that
`state` is a state machine. It saw that the register only loads constants, and
that its own value decides which.

## 7. Follow the button to the LED

```python
steps = dataflow.path("blinker.button", "blinker.led", registers=True)
for step in steps:
    print(step.signal, "in line", step.location.line)
```

```text
blinker.u_sync.d in line 22
blinker.u_sync.meta in line 4
blinker.u_sync.q in line 4
blinker.pressed in line 22
blinker.next in line 33
blinker.state in line 24
blinker.led in line 41
```

Each line is an assignment or a connection on the way. Three of them are
registers, `meta`, `q` and `state`, so a change of the button takes at least
three clock edges to reach the LED. Without `registers=True` the answer is
`None`, as no path is free of registers.

## 8. Rename a signal

```python
rewriter = verilox.Rewriter(design)
rewriter.rename("blinker", "pressed", "button_sync")
for path, text in rewriter.finish():
    for line in text.splitlines():
        if "button_sync" in line:
            print(line)
```

```text
  logic button_sync;
  sync2 u_sync (.clk, .d(button), .q(button_sync));
      OFF:     next = button_sync ? WAIT : OFF;
      ON:      next = button_sync ? ON : OFF;
    if (state == WAIT && !button_sync) error = 1'b1;
```

`finish` gives the new text of each file that changes, with your comments and
your spacing. It writes nothing. To keep the change, write `text` to `path`.

## Where to go from here

You have used the parts that most scripts need: `compile`, `instances`,
`dataflow` and `Rewriter`.

- Do a job: [list modules, ports and connections](recipes/hierarchy.md), [find
  out where a bit gets its value](recipes/trace.md), [check code in continuous
  integration](recipes/lint-ci.md), [change code with a
  script](recipes/edit.md), [review clocks and resets](recipes/clocks.md) or
  [work with a netlist](recipes/netlist.md).
- Look something up: [names, paths and results](names.md),
  [dataflow](dataflow.md) and
  [diagnostics](https://github.com/ranaumarnadeem/verilox/blob/main/docs/diagnostics.md).
- Move a script from Pyverilog: [Coming from Pyverilog](pyverilog.md).
