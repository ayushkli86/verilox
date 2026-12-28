# Check code in continuous integration

This page sets up a check that runs on every pull request, marks findings in
the changed code and lets old findings pass. The example has two mistakes:

```systemverilog
// timer.sv
module timer (
  input  logic       clk,
  input  logic       rst_n,
  input  logic       start,
  input  logic [7:0] ticks,
  output logic       busy,
  output logic       done
);
  logic [5:0] left;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) left <= '0;
    else if (start) left <= ticks;
    else if (left != 0) left <= left - 1'b1;

  always_comb begin
    if (left != 0) busy = 1'b1;
    done = (left == 1);
  end
endmodule
```

## Collect the findings

Two lists hold findings. The first one has what reading the code found, such
as a value that is cut off. The second one has what the analysis of the logic
found, such as a latch. A check needs both:

```python
import verilox

design = verilox.compile(["timer.sv"], top=["timer"])
findings = design.diagnostics
if not design.has_errors:
    findings += design.dataflow().diagnostics
for d in findings:
    print(d.severity, d.code, "in line", d.line, "-", d.message)
```

```text
warning W-WIDTH-TRUNC in line 14 - assignment truncates 8-bit value to 6 bits
warning W-LATCH-INFERRED in line 17 - latch inferred for 'timer.busy'
```

With an error in the first list the design is not complete, and the second
list would report things that follow from it. So the check leaves it out.

## Run it as a script

[lint.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/lint.py)
does this for a file list and prints each finding in the form that GitHub
shows next to the line in question. Copy the script into your repository. The
file list of the example is:

```text
// timer.f
timer.sv
--top timer
```

```sh
python lint.py timer.f
```

```text
::warning file=timer.sv,line=14,col=21,title=W-WIDTH-TRUNC::assignment truncates 8-bit value to 6 bits
::warning file=timer.sv,line=17,col=3,title=W-LATCH-INFERRED::latch inferred for 'timer.busy'
```

The script ends with the status 1, which fails the job, when there is an error
or a finding whose code is in its list `FAIL_ON`. These codes are a good
start:

| Code | Finding |
|---|---|
| `W-MULTI-DRIVER` | the same bits have more than one driver |
| `W-COMB-LOOP` | combinational logic feeds itself |
| `W-LATCH-INFERRED` | combinational logic keeps a value on some path |
| `W-SENSITIVITY` | a signal is missing in a sensitivity list |
| `W-RACE` | two clocked blocks depend on the order in which they run |
| `W-CASE-COVERED` | a `case` item is never chosen |
| `W-WIDTH-TRUNC` | an assignment cuts off bits, also in a function or task that is called |

[Diagnostics](https://github.com/ranaumarnadeem/verilox/blob/main/docs/diagnostics.md)
has all codes. Choose by code and not by the text of a message, which may
change between releases.

## Accept old findings

A design that is in use already may have findings that you do not want to
touch. Write them to a file and add it to your repository:

```sh
python lint.py timer.f --accepted accepted.txt --update
```

From then on only new findings count. The file has the message and the source
line of each finding but no line numbers, so it stays valid when code moves. A
finding is new when its line changes, or when there is one more with the same
message and line. An error always counts.

```sh
python lint.py timer.f --accepted accepted.txt
```

```text
```

Write the file again after an update of verilox, as it holds messages.

## Run it on every pull request

Save this as `.github/workflows/lint.yml`, with your own paths in the last
line:

```yaml
name: lint
on: pull_request
jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: actions/setup-python@v6
        with:
          python-version: "3.13"
      - run: pip install verilox==0.0.2
      - run: python scripts/lint.py rtl/design.f --accepted rtl/accepted.txt
```

`==0.0.2` takes no other release, as each 0.0 release may change the interface.
See [Stability](../stability.md).

Assertions, classes and other verification code are skipped with
`W-VERIF-SKIP`. Set `strict=True` in the call of `compile` if your files
should not have any.
