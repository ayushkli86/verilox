# Change code with a script

This page is for changes that touch several files or many places, such as a
new name for a port. You make the edits, look at them, let verilox read the
result and only then save it. Comments and spacing stay as they are. The
example is the folder
[stream](https://github.com/ranaumarnadeem/verilox/tree/main/examples/stream),
in which `top` has an instance of `fifo`.

## Make the edits

The FIFO gets a better name for its input and a new output that says how full
it is:

```python
import verilox

design = verilox.compile(file_lists=["stream/stream.f"])
rewriter = verilox.Rewriter(design)
rewriter.rename("fifo", "in", "word")
rewriter.add_port("fifo", "output", "logic [$clog2(DEPTH):0]", "used")
rewriter.insert("fifo", "assign used = wr - rd;")
texts = dict(rewriter.finish())
```

`texts` has the path and the new text of each file that changes. No file has
been written.

## Look at them

```python
import difflib
from pathlib import Path

for path, text in texts.items():
    old = Path(path).read_text(encoding="utf-8")
    for line in difflib.unified_diff(old.splitlines(), text.splitlines(), n=0, lineterm=""):
        if not line.startswith(("---", "+++")):
            print(line)
```

```text
@@ -6 +6 @@
-  input  word_pkg::word_t in,
+  input  word_pkg::word_t word,
@@ -10 +10,2 @@
-  output logic            empty
+  output logic            empty,
+  output logic [$clog2(DEPTH):0] used
@@ -21 +22 @@
-    if (push && !full) mem[wr[W-1:0]] <= in;
+    if (push && !full) mem[wr[W-1:0]] <= word;
@@ -30,0 +32 @@
+  assign used = wr - rd;
@@ -16 +16 @@
-    .clk, .rst_n, .push(valid), .in, .full, .pop(next), .out, .empty
+    .clk, .rst_n, .push(valid), .word(in), .full, .pop(next), .out, .empty
```

The second file is `top.sv`. Its instance had the short connection `.in`,
which stands for `.in(in)`. The port has a new name and the signal in `top`
does not, so verilox wrote the connection out.

## Check them before saving

Compile again with the new texts. A text with the path of a file is read in
place of that file, so nothing else in the call changes:

```python
result = verilox.compile(file_lists=["stream/stream.f"], texts=texts)
print(result.has_errors)

def outline(design):
    return [(inst.path, inst.definition) for inst in design.instances()]

print(outline(result) == outline(design))
```

```text
False
True
```

Compare more if the edit calls for it, for example the ports of the top module
or the `diagnostics` of the dataflow.

## Save them

```python
for path, text in texts.items():
    with open(path, "w", encoding="utf-8", newline="") as file:
        file.write(text)
```

`newline=""` keeps the line endings of the file on Windows.

## Edit the result of an edit

A rewriter works on the design as it was compiled. It does not know the names
that its own edits add. To go on, take a new one for the result:

```python
rewriter = verilox.Rewriter(result)
rewriter.rename("fifo", "used", "level")
texts.update(rewriter.finish())
```

## Change any piece of code

`replace` puts a text in place of a node of the [syntax tree](../syntax.md): an
expression, a statement, a data type, or an item of a module such as a
declaration or an `always` block.

```python
from pathlib import Path

blinker = verilox.compile(["blinker.sv"])
[root] = blinker.syntax()
edits = verilox.Rewriter(blinker)
for node in root.walk("BinaryExpr"):
    if node.text == "count + 1'b1":
        edits.replace(node, "count + STEP")
    elif node.text == "count == LIMIT":
        edits.replace(node.child("NameExpr"), "count & 7")
for node in root.walk("DataDecl"):
    if node.text == "logic pressed;":
        edits.replace(node, "logic pressed;\nlocalparam int STEP = 1;")
[(path, text)] = edits.finish()
old = Path("blinker.sv").read_text().splitlines()
print("\n".join(line for line in text.splitlines() if line not in old))
```

```text
  localparam int STEP = 1;
      count <= (state == WAIT) ? count + STEP : '0;
      WAIT:    next = (count & 7) == LIMIT ? ON : WAIT;
```

- An expression gets parentheses where it would fall apart without them.
- Several items can take the place of one, and an empty text removes it.
- Comments and line breaks inside the node go with it. Replace the smallest
  node that does the job.
- Names in the text are not checked. Compile the result to find one that is not
  declared.
- Names and ports are no such nodes: `rename`, `add_port` and `remove_port`
  change them with everything that refers to them.

[name_number.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/name_number.py)
gives a number in a module a name, and saves the file when the logic stays the
same:

```sh
python name_number.py timer.f timer 1 LAST
```

```text
changed timer.sv
```

## When an edit is refused

An edit that would break the code raises `ValueError`, and the rewriter goes
on without it:

```python
for old, new in [("in", "x"), ("word", "full"), ("word", "2nd")]:
    try:
        rewriter.rename("fifo", old, new)
    except ValueError as error:
        print(error)
```

```text
module 'fifo' does not declare 'in'
'full' is already declared in module 'fifo'
'2nd' is not a valid identifier
```

`replace` refuses code that a macro writes, code with an `ifdef` or `include` in
it, and a text that is not one node of the same sort. What only shows in the
whole file, such as a macro in the text that does not fit, raises the error in
`finish`.

A text that uses a name and the renaming of that name cannot go into one
rewriter: finish one first.

No call adds a connection to an instance. After `add_port` the new port of the
instance is open. To connect it, replace the `Instantiation` with one that has
the connection. [Writing
Verilog](../codegen.md#editing-source-files) lists what each call does.

## As a script

[rename.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/rename.py)
does all of this for one name:

```sh
python rename.py stream/stream.f fifo mem words
python rename.py stream/stream.f fifo push write
```

```text
changed fifo.sv
changed fifo.sv
changed top.sv
```
