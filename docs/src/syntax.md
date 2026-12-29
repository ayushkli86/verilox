# Syntax tree

`Design.syntax()` gives the source as a tree, for scripts that ask how code is
written: naming rules, comments, metrics. For what the code means, such as
widths, parameter values and what drives a signal, use `instances()` and
`dataflow()`: in the tree parameters keep their names and generate loops are
not unrolled.

```python
import verilox

design = verilox.compile(["timer.sv"])
[root] = design.syntax()
for node in root.walk("AlwaysConstruct"):
    print(node.location.line, node.text[:44])
```

```text
12 always_ff @(posedge clk or negedge rst_n) if
17 always_comb begin if (left != 0) busy = 1'b1
```

There is one root for each file. A file with syntax errors has one too, with
`Error` nodes for what could not be read.

## Nodes

A `Node` has a `kind`, its `text`, the `name` it declares, the places where it
starts and ends, its `parent` and its `children`. `walk` goes through
everything below a node, and `child` finds the first direct node of a kind:

```python
module = root.child("ModuleDecl")
print(module.name, module.location.line, module.end.line)
for port in module.child("PortList").children:
    print(port.name, "|", port.child("DataType").text)
```

```text
timer 2 21
clk | logic
rst_n | logic
start | logic
ticks | logic [7:0]
busy | logic
done | logic
```

A node holds other nodes and tokens. The operator of an expression is a token
directly in it:

```python
for node in root.walk("BinaryExpr"):
    left, right = node.children
    [operator] = [t.text for t in node.tokens() if t.parent == node]
    print(left.text, operator, right.text)
```

```text
left != 0
left - 1'b1
left != 0
left == 1
```

## Tokens and comments

`tokens()` lists the words, numbers and symbols of a node. With `trivia=True`
the spaces, comments and directives between them come too, so that the texts
together are the file:

```python
tokens = root.tokens(trivia=True)
print([t.text for t in tokens if t.kind == "comment"])
```

```text
['// timer.sv']
```

- Macros are expanded. The tokens that a macro stands for have its name in
  `macro` and the place of its use in `macro_location`; `location` is where
  their text is written, which can be in the `` `define``. The use itself has
  the kind `macro`.
- What `` `ifdef`` leaves out has no nodes. Its tokens have the kind `inactive`.
- An included file is part of the tree of the file that includes it.

## Check the style of code

[style.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/style.py)
looks for names that are not in lower case, generate blocks without a name and
comments with a TODO:

```systemverilog
// draft.sv
module draft #(parameter int N = 2) (input logic [N-1:0] dataIn, output logic [N-1:0] q);
  // TODO: add a reset
  for (genvar i = 0; i < N; i++) begin
    assign q[i] = !dataIn[i];
  end
endmodule
```

```sh
python style.py draft.sv
```

```text
...draft.sv:2:58: 'dataIn' is not in lower case
...draft.sv:3:3: // TODO: add a reset
...draft.sv:4:34: generate block without a name
```

## Kinds of nodes

[Node kinds](../syntax-kinds.md) lists every kind. The examples and the nodes
inside are from the tests of verilox. *Statements*
stands for the kinds that end in `Stmt` or `Block`, *expressions* for those
that end in `Expr`. `Error` is what could not be read.
