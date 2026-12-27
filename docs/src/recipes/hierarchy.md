# List modules, ports and connections

This page is for a design in several files: read it, print its instance tree,
write a table of ports and draw how the blocks are connected. The example is
the folder
[stream](https://github.com/ranaumarnadeem/verilox/tree/main/examples/stream),
in which a producer feeds a FIFO.

## Read the files

If you have a file list for other tools, use it. verilox reads the usual
options in it, such as `+incdir+`, `+define+`, `-v` and `-y`:

```python
import verilox

design = verilox.compile(file_lists=["stream/stream.f"])
for d in design.diagnostics:
    print(d)
print(design.tops, design.has_errors)
```

```text
['top'] False
```

Without a list, name the files and folders in the call:

```python
files = ["stream/word_pkg.sv", "stream/producer.sv", "stream/fifo.sv", "stream/top.sv"]
design = verilox.compile(files, top=["top"], include_dirs=["stream"])
```

- Modules and packages can come in any order. A file that defines macros has
  to come before the files that use them.
- `library_dirs` names folders in which verilox looks for the module `x` in
  `x.v` or `x.sv`.
- `defines={"SYNTHESIS": None, "WIDTH": "8"}` sets macros.

## Check that nothing is missing

A module that no file defines is an error, and its instances are left out:

```python
partial = verilox.compile(["stream/top.sv", "stream/word_pkg.sv"], top=["top"])
for d in partial.diagnostics:
    print(d.code, d.message)
print([inst.path for inst in partial.instances()])
```

```text
E-UNKNOWN-MODULE unknown module 'producer'
E-UNKNOWN-MODULE unknown module 'fifo'
['top']
```

If you want to see such instances, for example of vendor cells, read the
design with `blackbox_unknown=True`. They then have the kind `blackbox`.

## Print the tree

[tree.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/tree.py)
follows `Instance.children`:

```sh
python tree.py stream/stream.f
```

```text
top: top
  u_producer: producer
  u_fifo: fifo DEPTH=8
```

## List ports and connections

`ports` belongs to the module, `connections` to the instance. A value is a
path or an expression in the module around the instance, `None` for an open
port and `unknown()` for a port that is an interface:

```python
fifo = design.instance("top.u_fifo")
widths = {port.name: port.width for port in fifo.ports}
for pin in fifo.connections:
    print(pin.port, widths[pin.port], pin.value)
```

```text
clk 1 top.clk
rst_n 1 top.rst_n
push 1 top.valid
in 9 top.in
full 1 top.full
pop 1 top.next
out 9 top.out
empty 1 top.empty
```

[ports_csv.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/ports_csv.py)
writes the ports of all modules as a table. Send the output to a file and open
it in a spreadsheet:

```sh
python ports_csv.py stream/stream.f
```

```text
module,port,direction,width,type
top,clk,input,1,logic
top,rst_n,input,1,logic
top,next,input,1,logic
top,data,output,8,logic[7:0]
top,last,output,1,logic
top,empty,output,1,logic
producer,clk,input,1,logic
producer,rst_n,input,1,logic
producer,ready,input,1,logic
producer,valid,output,1,logic
producer,word,output,9,word_pkg::word_t
fifo,clk,input,1,logic
fifo,rst_n,input,1,logic
fifo,push,input,1,logic
fifo,in,input,9,word_pkg::word_t
fifo,full,output,1,logic
fifo,pop,input,1,logic
fifo,out,output,9,word_pkg::word_t
fifo,empty,output,1,logic
```

A module that is used with several sets of parameters has a row for each, as
its widths can differ. The second one is called `fifo#2`.

## Draw the blocks

[block_diagram.py](https://github.com/ranaumarnadeem/verilox/blob/main/bindings/python/examples/block_diagram.py)
asks the dataflow which outputs of one block reach the inputs of another, also
through logic between them. It does not follow interface, `inout` and `ref`
ports, but names them on the standard error output:

```sh
python block_diagram.py stream/stream.f top
```

```text
digraph {
  rankdir=LR;
  node [shape=box];
  "u_fifo" -> "u_producer" [label="full"];
  "u_producer" -> "u_fifo" [label="valid, word"];
}
```

`dot -Tsvg` from Graphviz turns this into a picture.

## Very large designs

With `expand=False`, verilox keeps the contents of a module once for each set
of parameters, however often the module is used. Ports, widths and connections
are the same as before:

```python
design = verilox.compile(file_lists=["stream/stream.f"], expand=False)
for inst in design.instances():
    if inst.parent is None:
        print("module", inst.path)
    else:
        print("  ", inst.name, "is a", inst.module)
```

```text
module top
   u_fifo is a fifo
   u_producer is a producer
module producer
module fifo
```

`dataflow()` needs all instances and raises `ValueError` for such a design.
