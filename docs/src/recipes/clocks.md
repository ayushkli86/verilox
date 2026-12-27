# Review clocks, resets and crossings

This page collects what a review of the clocks in a design needs: the domains,
the registers without a reset, and every place where a value goes from one
clock to another. The example has two clocks:

```systemverilog
// crossing.sv
module crossing (
  input  logic       clk_a, clk_b, rst_n, test_mode,
  input  logic       start,
  input  logic [3:0] value,
  output logic [3:0] total,
  output logic       busy
);
  logic       request, meta, go, clear, rst_b_n;
  logic [3:0] held;

  always_ff @(posedge clk_a or negedge rst_n)
    if (!rst_n) request <= 1'b0;
    else request <= start;

  always_ff @(posedge clk_a)
    if (start) held <= value;

  always_ff @(posedge clk_b or negedge rst_n)
    if (!rst_n) {go, meta} <= '0;
    else {go, meta} <= {meta, request};

  always_ff @(posedge clk_b or negedge rst_b_n)
    if (!rst_b_n) total <= '0;
    else if (go) total <= total + held;

  always_ff @(posedge clk_b or negedge rst_n)
    if (!rst_n) clear <= 1'b0;
    else clear <= (total == 4'd15);

  always_ff @(posedge clk_b) busy <= request | go;

  assign rst_b_n = rst_n & (test_mode | ~clear);
endmodule
```

## Get the report

[clock_report.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/clock_report.py)
prints it:

```sh
python clock_report.py crossing.sv
```

```text
Clock domains
  crossing.clk_a: 2 registers
  crossing.clk_b: 5 registers
Registers without a reset
  crossing.held
  crossing.busy
Crossings
  none: crossing.request -> crossing.busy (data)
  enable: crossing.held -> crossing.total (data)
  synchronizer: crossing.request -> crossing.meta (data)
```

Read it from the top:

- **Registers without a reset.** Fine for data that is only used together with
  a valid bit, such as `held`. Look at control bits, such as `busy`.
- **`none`.** The value can change just when the other clock samples it. Look
  at each of these.
- **`skewed`.** Each bit has a synchronizer, but the bits of a bus can arrive
  a cycle apart. Right only when one bit changes at a time.
- **`enable`.** The value is loaded only when the receiving clock domain says
  so. Check that it stays the same until then.
- **`synchronizer`.** Two or more flip-flops in a row, or the same for a
  reset.

[Dataflow](../dataflow.md#clock-domains-and-crossings) says exactly when a
crossing counts as protected.

> An empty list is no proof. Top-level inputs, latches and cells of unknown
> contents have no known clock, so what comes from them is left out.

## Look at one crossing

`path` shows the logic between the two registers:

```python
import verilox

dataflow = verilox.compile(["crossing.sv"], top=["crossing"]).dataflow()
for crossing in dataflow.clock_crossings():
    if crossing.protection == "none":
        for step in dataflow.path(crossing.source[0], crossing.target[0]):
            print("line", step.location.line, step.signal, "=", step.value)
```

```text
line 31 crossing.busy = (crossing.request | crossing.go)
```

`busy` reads `request` directly. It should read `go`, which is the
synchronized copy.

## Clocks that belong together

Two inputs are two clocks. If the same clock drives both, say so:

```python
same = [["crossing.clk_a", "crossing.clk_b"]]
print(dataflow.clock_crossings(same=same))
```

```text
[]
```

## Check the test mode

A scan test needs every clock and every asynchronous reset under control of
the inputs. `test_issues` lists the ones that are not. Ask once for normal
operation and once with the test mode on:

```python
for test_mode in (0, 1):
    mode = dataflow.with_constants({"crossing.test_mode": test_mode})
    print(test_mode, [(issue.kind, issue.source) for issue in mode.test_issues()])
```

```text
0 [('derived reset', 'crossing.rst_b_n')]
1 []
```

`rst_b_n` depends on the register `clear`, and `test_mode` turns that off. If
the design has a scan chain, `scan_chain` follows it from its output. See
[Test checks](../dataflow.md#test-checks).

## Write a table

[registers_csv.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/registers_csv.py)
prints all registers for a spreadsheet. Several resets of one register are
separated by `;`:

```sh
python registers_csv.py crossing.sv
```

```text
register,bits,clock,edge,reset,reset value,enables
crossing.request,1,crossing.clk_a,posedge,!crossing.rst_n,1'b0,
crossing.held,4,crossing.clk_a,posedge,,,crossing.start
crossing.meta,1,crossing.clk_b,posedge,!crossing.rst_n,1'b0,
crossing.go,1,crossing.clk_b,posedge,!crossing.rst_n,1'b0,
crossing.total,4,crossing.clk_b,posedge,!crossing.rst_b_n,4'b0,crossing.go
crossing.clear,1,crossing.clk_b,posedge,!crossing.rst_n,1'b0,
crossing.busy,1,crossing.clk_b,posedge,,,
```
