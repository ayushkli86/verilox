# Diagnostics

Every diagnostic has a stable code: `E-` for errors, `W-` for warnings and
`N-` for notes. Messages are lowercase and name the construct. Each entry
below shows a test fixture that produces the code and what verilox reports
for it. Positions are `line:col` in the text shown.

This file is generated from the fixtures and their snapshots by
`crates/verilox-testkit/tests/diagnostics_doc.rs`.

## `E-MACRO-UNDEFINED`

Use of an undefined macro, error.

Example, `tests/fixtures/preprocess/error_undefined_macro.sv`:

```systemverilog
module m;
  logic [`NOT_DEFINED-1:0] x;
endmodule
```

Reports:

```text
E-MACRO-UNDEFINED 2:10 undefined macro 'NOT_DEFINED'
```

## `E-MACRO-ARGS`

Wrong number of macro arguments, or unterminated argument list, error.

Example, `tests/fixtures/preprocess/error_macro_arg_count.sv`:

```systemverilog
`define ADD(a, b) ((a) + (b))
module m;
  localparam int P = `ADD(1, 2, 3);
endmodule
```

Reports:

```text
E-MACRO-ARGS 3:22 macro 'ADD' takes 2 arguments, 3 given
```

## `E-MACRO-RECURSION`

Macro expands to itself, error.

Example, `tests/fixtures/preprocess/error_macro_recursion.sv`:

```systemverilog
`define LOOP `LOOP + 1
module m;
  localparam int P = `LOOP;
endmodule
```

Reports:

```text
E-MACRO-RECURSION 1:14 macro 'LOOP' expands to itself
  note: 3:22 in expansion of macro 'LOOP'
```

## `W-MACRO-REDEFINED`

Macro redefined; last definition wins, warning.

Example, `tests/fixtures/preprocess/define_redefine.sv`:

```systemverilog
`define W 4
`define W 8
module m (output logic [`W-1:0] y);
  assign y = '0;
endmodule
```

Reports:

```text
W-MACRO-REDEFINED 2:9 macro 'W' redefined
  note: 1:9 previous definition
```

## `E-INCLUDE-CYCLE`

Recursive `include without a guard, error.

Example, `tests/fixtures/preprocess/error_include_cycle.sv`:

```systemverilog
`include "cycle_a.svh"
module m;
endmodule
```

Reports:

```text
E-INCLUDE-CYCLE preprocess/inc/cycle_b.svh:1:1 recursive `include of 'cycle_a.svh' (preprocess/inc/cycle_a.svh -> preprocess/inc/cycle_b.svh -> preprocess/inc/cycle_a.svh)
```

## `E-INCLUDE-NOT-FOUND`

Include file not found on the search path, error.

Example, `tests/fixtures/preprocess/error_include_not_found.sv`:

```systemverilog
`include "does_not_exist.svh"
module m;
endmodule
```

Reports:

```text
E-INCLUDE-NOT-FOUND 1:1 cannot find include file 'does_not_exist.svh' (searched: preprocess)
```

## `E-UNTERMINATED-CONDITIONAL`

`ifdef without `endif, error.

Example, `tests/fixtures/preprocess/error_unterminated_ifdef.sv`:

```systemverilog
module m;
endmodule
`ifdef SOMETHING
module n;
endmodule
```

Reports:

```text
E-UNTERMINATED-CONDITIONAL 3:1 `ifdef without a matching `endif
```

## `E-STRAY-DIRECTIVE`

`else, `elsif or `endif without `ifdef, error.

Example, `tests/fixtures/preprocess/error_stray_endif.sv`:

```systemverilog
module m;
endmodule
`endif
```

Reports:

```text
E-STRAY-DIRECTIVE 3:1 `endif without a matching `ifdef
```

## `E-BAD-DIRECTIVE`

Malformed compiler directive, error.

Example, `tests/fixtures/preprocess/error_bad_directive.sv`:

```systemverilog
`default_nettype bogus
`timescale 1ns / 10ns
module m (input logic a, output logic y);
  assign y = a;
endmodule
```

Reports:

```text
E-BAD-DIRECTIVE 1:1 `default_nettype expects a net type or none
E-BAD-DIRECTIVE 2:1 `timescale precision is coarser than its unit
```

## `N-PRAGMA-UNKNOWN`

Unknown `pragma ignored, note.

Example, `tests/fixtures/preprocess/pragma_directive.sv`:

```systemverilog
`pragma verilox_unknown_pragma value
module m;
endmodule
```

Reports:

```text
N-PRAGMA-UNKNOWN 1:9 unknown pragma 'verilox_unknown_pragma' ignored
```

## `E-RESETALL`

`resetall inside a design element, error.

Example, `tests/fixtures/parse/error_resetall_in_module.sv`:

```systemverilog
`resetall
module m;
`resetall
  wire w;
endmodule
`resetall
module n;
endmodule
```

Reports:

```text
E-RESETALL 3:1 `resetall inside a design element
```

## `E-TRANSLATE-OFF`

translate_off comment without a matching translate_on before the end of the file, error.

Example, `tests/fixtures/preprocess/error_translate_off_open.sv`:

```systemverilog
module m (input logic a, output logic y);
  assign y = a;
endmodule
// synthesis translate_off
module sim_only;
endmodule
```

Reports:

```text
E-TRANSLATE-OFF 4:1 translate_off without a matching translate_on; the rest of the file is skipped
```

## `E-BAD-DIGIT`

Digit not valid for the literal's base, error.

Example, `tests/fixtures/lex/error_bad_digit.sv`:

```systemverilog
module m;
  localparam logic [3:0] X = 4'b102;
endmodule
```

Reports:

```text
E-BAD-DIGIT 2:35 digit '2' is not valid in a binary literal
```

## `E-BAD-LITERAL-SIZE`

Literal size of zero, or wider than 2^24 - 1 bits, error.

Example, `tests/fixtures/lex/error_zero_width_literal.sv`:

```systemverilog
module m;
  localparam logic X = 0'h1;
endmodule
```

Reports:

```text
E-BAD-LITERAL-SIZE 2:24 size of a sized literal must be greater than zero
```

## `E-UNTERMINATED-STRING`

Newline or end of file inside a string, error.

Example, `tests/fixtures/lex/error_unterminated_string.sv`:

```systemverilog
module m;
  localparam string S = "no closing quote;
endmodule
```

Reports:

```text
E-UNTERMINATED-STRING 2:25 unterminated string literal
```

## `E-UNTERMINATED-COMMENT`

Block comment without */, error.

Example, `tests/fixtures/lex/error_unterminated_comment.sv`:

```systemverilog
module m;
endmodule
/* never closed
```

Reports:

```text
E-UNTERMINATED-COMMENT 3:1 unterminated block comment
```

## `E-UNEXPECTED-CHAR`

Character that cannot start a token, error.

Example, `tests/fixtures/lex/error_unexpected_char.sv`:

```systemverilog
module m (input logic a, output logic y);
  assign y = a § 1'b1;
endmodule
```

Reports:

```text
E-UNEXPECTED-CHAR 2:16 unexpected character '§' (U+00A7)
```

## `E-EXPECTED-TOKEN`

Parser expected a specific token, error.

Example, `tests/fixtures/parse/error_bad_expression.sv`:

```systemverilog
module m (input logic a, b, output logic y, z);
  assign y = a + ;
  assign z = a & b;
endmodule
```

Reports:

```text
E-EXPECTED-TOKEN 2:18 expected expression, found ';'
```

## `E-NESTING-DEPTH`

Nesting deeper than the parser supports, error.

Example, `tests/fixtures/parse/error_nesting_depth.sv`:

```systemverilog
module m (input logic a, output logic y, z);
  assign y = ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((a))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
  assign z = a;
endmodule
```

Reports:

```text
E-NESTING-DEPTH 2:525 expression nested more than 512 levels deep
```

## `W-VERIF-SKIP`

Verification construct skipped, warning.

Example, `tests/fixtures/parse/default_disable.sv`:

```systemverilog
module m (input logic clk, rst_n, output logic q);
  default disable iff (!rst_n);
  assign q = clk;
endmodule
```

Reports:

```text
W-VERIF-SKIP 2:3 skipped default disable
```

## `E-VERIF-SKIP`

Verification construct skipped, in strict mode, error.

Example, `tests/fixtures/parse/verif_skip_strict.sv`:

```systemverilog
class txn;
  rand bit [7:0] data;
endclass

module m;
endmodule
```

Reports:

```text
E-VERIF-SKIP 1:1 class declaration is not allowed in strict mode
```

## `N-NONSYNTH`

Non-synthesizable construct that analysis ignores or uses only in part, note.

Example, `tests/fixtures/parse/cell_library_module.v`:

```systemverilog
`timescale 1ns/1ps
`celldefine
module lib_dff (CLK, D, Q);
  input CLK, D;
  output Q;
  udp_dff i0 (Q, CLK, D);
  specify
    (posedge CLK => (Q +: D)) = (0.1, 0.1);
  endspecify
endmodule
`endcelldefine

primitive udp_dff (q, clk, d);
  output q;
  reg q;
  input clk, d;
  table
    (01) 0 : ? : 0;
    (01) 1 : ? : 1;
    (0?) ? : ? : -;
    ?   (??) : ? : -;
  endtable
endprimitive
```

Reports:

```text
N-NONSYNTH 7:3 specify block is kept but ignored by analysis
```

## `W-MODULE-REDEFINED`

Module, interface, primitive or package defined twice; last definition wins, warning.

Example, `tests/fixtures/dataflow/module_redefined.sv`:

```systemverilog
package p;
  localparam logic [3:0] K = 4'd1;
endpackage

module leaf (output logic y);
  assign y = 1'b0;
endmodule

module leaf (output logic y);
  assign y = 1'b1;
endmodule

package p;
  localparam logic [3:0] K = 4'd2;
endpackage

module top (output logic y, output logic [3:0] k);
  leaf u (.y);
  assign k = p::K;
endmodule
```

Reports:

```text
W-MODULE-REDEFINED 9:8 module 'leaf' is defined again
  note: 5:8 previous definition, which is not used
W-MODULE-REDEFINED 13:9 package 'p' is defined again
  note: 1:9 previous definition, which is not used
```

## `E-UNDECLARED`

Undeclared identifier, error.

Example, `tests/fixtures/elab/error_block_index.sv`:

```systemverilog
module top (input logic a, output logic y);
  for (genvar i = 0; i < 2; i++) begin : g
    logic t;
    assign t = a;
  end
  assign y = g[2].t;
endmodule
```

Reports:

```text
E-UNDECLARED 6:14 'g[2]' does not exist
```

## `E-AMBIGUOUS-IMPORT`

Name that wildcard imports of two packages offer, error.

Example, `tests/fixtures/elab/error_ambiguous_import.sv`:

```systemverilog
package base;
  localparam int B = 5;
endpackage

package one;
  import base::B;
  export base::B;
  localparam int S = 1;
  typedef logic [3:0] nib_t;
  function automatic int inc(input int n);
    return n + 1;
  endfunction
endpackage

package two;
  import base::B;
  export base::B;
  localparam int S = 2;
  typedef logic [3:0] nib_t;
  function automatic int inc(input int n);
    return n + 1;
  endfunction
endpackage

module leaf (input int i);
endmodule

module top (input int i, output int y, z, output logic [4:0] b);
  import one::*;
  import two::*;
// ...
```

Reports:

```text
E-AMBIGUOUS-IMPORT 31:10 'S' is in both of the packages 'one' and 'two'
E-AMBIGUOUS-IMPORT 33:3 'nib_t' is in both of the packages 'one' and 'two'
E-AMBIGUOUS-IMPORT 34:14 'S' is in both of the packages 'one' and 'two'
E-AMBIGUOUS-IMPORT 35:14 'inc' is in both of the packages 'one' and 'two'
```

## `E-NOT-CONST`

Signal in an expression that has to be constant, error.

Example, `tests/fixtures/elab/error_not_constant.sv`:

```systemverilog
module leaf #(parameter int P = 1) (input logic i);
endmodule
module top (input logic [7:0] a, input logic s, output logic [7:0] w, x, y, z);
  localparam int VALUE = a + a;
  logic [s:0] range;
  if (s) begin : g logic q; end
  case (a) 0: begin : h logic q; end endcase
  for (genvar i = 0; i < a; i++) begin : l logic q; end
  leaf #(.P(s)) u (.i(s));
  typedef enum logic [7:0] {A, B = a} e_t;
  assign w = {s{1'b1}};
  assign x = a[s:0];
  assign y = a[1 +: s];
  assign z = s'(a);
  function automatic int f(int n);
    return n + s;
  endfunction
  function automatic int g2(int n);
    return f(n) + f(n);
  endfunction
  localparam int CALL = g2(3);
  localparam int SIZE = $bits(a);
  localparam int TAKEN = SIZE == 8 ? 1 : a;
endmodule
```

Reports:

```text
E-NOT-CONST 4:26 'a' is not constant
E-NOT-CONST 5:10 's' is not constant
E-NOT-CONST 6:7 's' is not constant
E-NOT-CONST 7:9 'a' is not constant
E-NOT-CONST 8:26 'a' is not constant
E-NOT-CONST 9:13 's' is not constant
E-NOT-CONST 10:36 'a' is not constant
E-NOT-CONST 11:15 's' is not constant
E-NOT-CONST 12:16 's' is not constant
E-NOT-CONST 13:21 's' is not constant
E-NOT-CONST 14:14 's' is not constant
E-NOT-CONST 21:25 's' in function 'f' is not constant
```

## `W-CONST-UNKNOWN`

Constant expression with a part that is not evaluated, warning.

Example, `tests/fixtures/dataflow/constant_unknown.sv`:

```systemverilog
module top (output logic [7:0] y);
  localparam int A = ($typename(int) == "int") + 1;
  localparam time T = 10ns;
  if ($sformatf("%0d", A) == "2") begin : g logic q; end
  function automatic int f(int n);
    if (n > 3) return $sformatf("%0d", n) == "4";
    return n;
  endfunction
  localparam int F3 = f(3);
  localparam int F4 = f(4);
  localparam int AGAIN = A + F4;
  localparam logic [3:0] X = 'x;
  localparam int FROM_X = X;
  localparam int NOT_TAKEN = F3 == 3 ? 7 : $typename(int) == "int";
  localparam bit NOT_NEEDED = F3 != 3 && $typename(int) == "int";
  assign y = FROM_X + NOT_TAKEN + NOT_NEEDED;
endmodule
```

Reports:

```text
W-CONST-UNKNOWN 2:23 '$typename(int)' is not evaluated, so the constant is unknown
W-CONST-UNKNOWN 3:23 '10ns' is not evaluated, so the constant is unknown
W-CONST-UNKNOWN 4:7 '$sformatf("%0d", A)' is not evaluated, so the constant is unknown
W-CONST-UNKNOWN 10:23 '$sformatf("%0d", n)' in function 'f' is not evaluated, so the constant is unknown
```

## `E-UNKNOWN-MODULE`

Instance of an undefined module, error.

Example, `tests/fixtures/elab/error_unknown_module.sv`:

```systemverilog
module top (input logic a, output logic y);
  missing_cell u0 (.a(a), .y(y));
endmodule
```

Reports:

```text
E-UNKNOWN-MODULE 2:3 unknown module 'missing_cell'
```

## `E-INSTANCE-NAME`

Instance without a name of something that is not a primitive, error.

Example, `tests/fixtures/elab/error_instance_name.sv`:

```systemverilog
primitive inv (output y, input a);
  table
    0 : 1;
    1 : 0;
  endtable
endprimitive

module child (input logic a, output logic y);
  assign y = !a;
endmodule

module top (input logic a, output logic x, y, z);
  inv (x, a);
  child (.a(a), .y(y));
  child u_child (.a(a), .y(z));
endmodule
```

Reports:

```text
E-INSTANCE-NAME 14:3 instance of 'child' has no name
```

## `E-MODPORT-DIR`

Signal driven against its modport direction, error.

Example, `tests/fixtures/elab/error_modport_direction.sv`:

```systemverilog
interface bus_if;
  logic valid;
  modport dst (input valid);
endinterface

module sink (bus_if.dst b);
  assign b.valid = 1'b0;
endmodule

module top;
  bus_if bus ();
  sink u (.b(bus));
endmodule
```

Reports:

```text
E-MODPORT-DIR 7:10 'valid' is an input of modport 'dst' and cannot be driven
```

## `E-INTERFACE-PORT`

Interface port left open, or connected to something that does not fit it, error.

Example, `tests/fixtures/elab/error_interface_connection.sv`:

```systemverilog
interface bus;
  logic d;
  modport m (output d);
  modport s (input d);
endinterface

interface other;
  logic d;
endinterface

module sink (bus.s b, output logic q);
  assign q = b.d;
endmodule

module top (input logic n, output logic [4:0] q);
  bus x ();
  other o ();
  assign x.d = n, o.d = n;
  sink u0 (.b(x.s), .q(q[0]));
  sink u1 (.q(q[1]));
  sink u2 (.b(n), .q(q[2]));
  sink u3 (.b(o), .q(q[3]));
  sink u4 (.b(x.m), .q(q[4]));
endmodule
```

Reports:

```text
E-INTERFACE-PORT 20:8 interface port 'b' of 'u1' is not connected
E-INTERFACE-PORT 21:12 interface port 'b' of 'u2' is not connected to an interface
E-INTERFACE-PORT 22:12 interface port 'b' of 'u3' is connected to a 'other', not a 'bus'
E-INTERFACE-PORT 23:12 interface port 'b' of 'u4' uses modport 's' but is connected through modport 'm'
```

## `E-PARAM-LOCAL`

Override of a localparam, error.

Example, `tests/fixtures/elab/error_localparam_override.sv`:

```systemverilog
module leaf #(parameter int W = 4) (output logic [W-1:0] y);
  localparam int D = W * 2;
  assign y = '1;
endmodule

module top (output logic [7:0] y0, output logic [3:0] y1);
  leaf #(.W(8))        u_ok  (.y(y0));
  leaf #(.W(4), .D(3)) u_bad (.y(y1));
endmodule
```

Reports:

```text
E-PARAM-LOCAL 8:17 cannot override localparam 'D' of 'leaf'
```

## `E-PARAM-UNKNOWN`

Override of a parameter that does not exist, error.

Example, `tests/fixtures/elab/error_param_unknown.sv`:

```systemverilog
module leaf #(parameter int W = 4) (output logic [W-1:0] y);
  assign y = '1;
endmodule

module top (output logic [7:0] y0, output logic [5:0] y1);
  leaf #(.W(8))            u_ok  (.y(y0));
  leaf #(.W(6), .DEPTH(2)) u_bad (.y(y1));
endmodule
```

Reports:

```text
E-PARAM-UNKNOWN 7:17 'leaf' has no parameter 'DEPTH'
```

## `E-PORT-TWICE`

Port connected twice in one instance, error.

Example, `tests/fixtures/elab/error_port_twice.sv`:

```systemverilog
module leaf (input logic a, output logic y);
  assign y = a;
endmodule
module top (input logic p, q, output logic y);
  leaf u (.a(p), .a(q), .y(y));
endmodule
```

Reports:

```text
E-PORT-TWICE 5:18 port 'a' is connected twice
```

## `E-PORT-UNKNOWN`

Connection to a port that does not exist, error.

Example, `tests/fixtures/elab/error_port_unknown.sv`:

```systemverilog
module leaf (input logic a, output logic y);
  assign y = ~a;
endmodule

module top (input logic a, output logic y0, y1);
  leaf u_ok  (.a(a), .y(y0));
  leaf u_bad (.a(a), .y(y1), .en(1'b1));
endmodule
```

Reports:

```text
E-PORT-UNKNOWN 7:30 port 'en' does not exist in 'leaf'
```

## `E-ENUM-DUP`

Duplicate enum value, error.

Example, `tests/fixtures/elab/error_enum_duplicate_value.sv`:

```systemverilog
module top (output logic [1:0] y, z);
  typedef enum logic [1:0] {RED = 2'd1, GREEN, BLUE = 2'd2} bad_t;
  typedef enum logic [1:0] {OFF, ON} ok_t;
  assign y = BLUE;
  assign z = ON;
endmodule
```

Reports:

```text
E-ENUM-DUP 2:48 enum value of 'BLUE' duplicates 'GREEN'
```

## `E-ENUM-VALUE`

Enum value that the base type cannot hold, or a sized one of another width, error.

Example, `tests/fixtures/elab/error_enum_value.sv`:

```systemverilog
module top (output logic [2:0] y);
  enum logic [2:0] {G = 4'h2, L = 3'h3, M = 5} e;
  assign y = e;
endmodule
```

Reports:

```text
E-ENUM-VALUE 2:25 value of enum constant 'G' is 4 bits wide, its base type 3
```

## `E-ENUM-ASSIGN`

Value that is not of the enum type assigned to an enum variable, error.

Example, `tests/fixtures/elab/error_enum_assign.sv`:

```systemverilog
module top (input logic [1:0] d, output logic [1:0] y);
  typedef enum logic [1:0] {A, B, C} abc_t;
  typedef enum logic [1:0] {X, Y, Z} xyz_t;
  abc_t s, t, u, v, w;
  always_comb begin
    s = 1;
    t = A + 1;
    u = X;
    v = B;
    v += 1;
    w = C;
    w++;
  end
  assign y = s ^ t ^ u ^ v ^ w;
endmodule
```

Reports:

```text
E-ENUM-ASSIGN 6:5 value assigned to a variable of type 'top.abc_t' is not of that type
E-ENUM-ASSIGN 7:5 value assigned to a variable of type 'top.abc_t' is not of that type
E-ENUM-ASSIGN 8:5 value assigned to a variable of type 'top.abc_t' is not of that type
E-ENUM-ASSIGN 10:5 value assigned to a variable of type 'top.abc_t' is not of that type
E-ENUM-ASSIGN 12:5 value assigned to a variable of type 'top.abc_t' is not of that type
```

## `E-UNKNOWN-TYPE`

Type name that nothing declares, or a forward typedef that is never completed, error.

Example, `tests/fixtures/elab/error_typedef_interface_type.sv`:

```systemverilog
interface bus;
  logic d;
endinterface

module user (bus b);
  typedef b.word_t word_t;
  typedef b.d d_t;
  word_t w;
  d_t d;
endmodule

module top;
  bus b ();
  user u (.b(b));
endmodule
```

Reports:

```text
E-UNKNOWN-TYPE 6:11 unknown type 'b.word_t'
E-UNKNOWN-TYPE 7:11 unknown type 'b.d'
```

## `E-SPECPARAM`

Specparam used in the value of a parameter, error.

Example, `tests/fixtures/elab/error_specparam.sv`:

```systemverilog
module top (input logic a, output logic y);
  specparam delay = 50;
  specparam twice = 2 * delay;
  parameter p = delay + 2;
  localparam q = 1 + twice;
  localparam r = 3;
  parameter s = r + 1;
  assign y = a;
endmodule
```

Reports:

```text
E-SPECPARAM 4:17 specparam 'delay' is used in a parameter
E-SPECPARAM 5:22 specparam 'twice' is used in a parameter
```

## `E-PACKED-INIT`

Default value on a member of a packed structure, error.

Example, `tests/fixtures/elab/error_packed_init.sv`:

```systemverilog
module top (input logic [3:0] a, output logic [7:0] y);
  typedef struct packed {
    logic [3:0] hi = 4'h5;
    logic [3:0] lo;
  } bad_t;
  typedef struct {
    logic [3:0] hi = 4'h5;
    logic [3:0] lo;
  } good_t;
  bad_t b;
  good_t g;
  assign b = {a, a};
  assign y = b;
endmodule
```

Reports:

```text
E-PACKED-INIT 3:22 member 'hi' of a packed structure has a default value
```

## `E-SELECT-WIDTH`

Indexed part-select whose width is not positive, error.

Example, `tests/fixtures/elab/error_select_width.sv`:

```systemverilog
module top #(parameter int Z = 0) (input logic [7:0] a, output logic [7:0] y);
  localparam int N = -2;
  logic [7:0] t;
  assign t[4+:Z] = a[1+:Z];
  assign t[3:0] = a[7-:N];
  assign y = {a[4+:4], t[3-:4]};
endmodule
```

Reports:

```text
E-SELECT-WIDTH 4:15 width of an indexed part-select is 0, it must be positive
E-SELECT-WIDTH 4:25 width of an indexed part-select is 0, it must be positive
E-SELECT-WIDTH 5:24 width of an indexed part-select is -2, it must be positive
```

## `E-REPLICATION-COUNT`

Replication count that is negative, unknown, or 0 outside a concatenation, error.

Example, `tests/fixtures/elab/error_replication_count.sv`:

```systemverilog
module top #(parameter int W = 8) (input logic [7:0] a, output logic [7:0] y1, y2, y3, y4, y5);
  localparam logic [7:0] NONE = {(W - 8){1'b1}};
  localparam logic [7:0] SOME = {{(W - 8){1'b1}}, 4'd5};
  assign y1 = {(W - 8){1'b0}} >>> 1;
  assign y2 = {{(W - 8){1'b0}}, a};
  assign y3 = {(W - 9){a[0]}};
  assign y4 = {2'bx1{a[0]}};
  if (W > 8) begin : g
    assign y5 = {(W - 8){1'b0}};
  end else begin : h
    assign y5 = W > 8 ? {(W - 8){1'b0}} : a;
  end
endmodule
```

Reports:

```text
E-REPLICATION-COUNT 2:33 replication count is 0 outside a concatenation
E-REPLICATION-COUNT 4:15 replication count is 0 outside a concatenation
E-REPLICATION-COUNT 6:15 replication count is -1, it must not be negative
E-REPLICATION-COUNT 7:15 replication count is unknown
```

## `E-STREAM-WIDTH`

Stream wider than the value it is assigned to, error.

Example, `tests/fixtures/elab/error_stream_width.sv`:

```systemverilog
module top (input logic [7:0] a, input logic [7:0] b, output logic [15:0] y, output logic [7:0] z);
  logic [7:0] init = {<<{a, b}};
  logic [7:0] narrow;
  assign z = {<<4{a, b}};
  always_comb narrow = {>>{a, b}};
  assign y = {<<8{a, b}};
endmodule
```

Reports:

```text
E-STREAM-WIDTH 2:15 stream of 16 bits does not fit the 8-bit value it is assigned to
E-STREAM-WIDTH 4:10 stream of 16 bits does not fit the 8-bit value it is assigned to
E-STREAM-WIDTH 5:15 stream of 16 bits does not fit the 8-bit value it is assigned to
```

## `E-PATTERN-COUNT`

Assignment pattern or array concatenation that does not give each element or member one value, error.

Example, `tests/fixtures/elab/error_pattern_count.sv`:

```systemverilog
module top (input logic [7:0] a, output logic [7:0] y);
  typedef struct {
    logic [7:0] lo;
    logic [7:0] hi;
  } pair_t;
  pair_t two[1:0] = '{0, 0, 1, 1};
  pair_t one = '{a, a, a};
  logic [7:0] m[3:0] = '{a, a, a};
  pair_t ok1 = '{a, 8'd1};
  logic [7:0] ok2[3:0] = '{4{a}};
  logic [7:0] ok3[3:0] = '{default: a};
  pair_t ok4[1:0] = '{'{a, a}, '{a, a}};
  assign y = ok1.lo ^ ok2[0] ^ ok3[1] ^ ok4[0].hi;
endmodule
```

Reports:

```text
E-PATTERN-COUNT 6:10 assignment pattern has 4 values for 2 elements
E-PATTERN-COUNT 7:10 assignment pattern has 3 values for 2 members
E-PATTERN-COUNT 8:15 assignment pattern has 3 values for 4 elements
```

## `E-REDECLARED`

Name declared twice in one scope, error.

Example, `tests/fixtures/elab/error_file_typedef_twice.sv`:

```systemverilog
typedef logic [3:0] word_t;
typedef logic [7:0] word_t;
parameter int N = 1;
parameter int N = 2;
package p; typedef logic [1:0] word_t; endpackage
module top (output word_t y);
  typedef logic word_t;
  word_t one;
  assign one = 1'b1;
  assign y = '1;
endmodule
```

Reports:

```text
E-REDECLARED 2:1 'word_t' is already declared in this scope
E-REDECLARED 4:15 'N' is already declared in this scope
```

## `E-VAR-DRIVERS`

Variable with a continuous driver and another driver, error.

Example, `tests/fixtures/elab/error_var_drivers.sv`:

```systemverilog
module src (output logic [3:0] o);
  assign o = 4'd1;
endmodule

module top (input logic clk, input logic [3:0] d, output logic [3:0] m, n, p, s);
  assign m = d;
  always_ff @(posedge clk) m <= ~d;
  assign n = d;
  assign n = ~d;
  src u (.o(p));
  always_comb p = d;
  assign s[1:0] = d[1:0];
  always_comb s[3:2] = d[3:2];
endmodule
```

Reports:

```text
E-VAR-DRIVERS 6:10 variable 'm' has a continuous driver and another driver
E-VAR-DRIVERS 8:10 variable 'n' has a continuous driver and another driver
E-VAR-DRIVERS 10:10 variable 'p' has a continuous driver and another driver
```

## `E-PROC-NET`

Procedural assignment to a net, error.

Example, `tests/fixtures/elab/error_proc_net.sv`:

```systemverilog
module top (input logic a, output wire w, output logic v);
  wire [3:0] c;
  initial w = 1'b0;
  always @* begin
    v = a;
    c[0] = a;
  end
  initial c++;
endmodule
```

Reports:

```text
E-PROC-NET 3:11 net 'w' is assigned in procedural code
E-PROC-NET 6:5 net 'c' is assigned in procedural code
E-PROC-NET 8:11 net 'c' is assigned in procedural code
```

## `E-CALL-ARGS`

Call that leaves out an argument without a default, or gives one that does not exist, error.

Example, `tests/fixtures/elab/error_call_arguments.sv`:

```systemverilog
module top (input logic a, output logic w, x, y, z);
  function automatic logic f(input logic p, q, r = 1'b0);
    return p & q & r;
  endfunction
  assign w = f(a, a);
  assign x = f(a);
  assign y = f(a, a, a, a);
  assign z = f(.p(a), .q(a), .s(a));
endmodule
```

Reports:

```text
E-CALL-ARGS 6:14 call has no value for argument 'q'
E-CALL-ARGS 7:14 call has more than 3 arguments
E-CALL-ARGS 8:14 call names 's', which is not an argument
```

## `E-AUTOMATIC-NONBLOCKING`

Nonblocking assignment to an automatic variable, error.

Example, `tests/fixtures/elab/error_nonblocking_automatic.sv`:

```systemverilog
module top (input logic clk, d, output logic q, r, s);
  task automatic load(input logic x, output logic y);
    y <= x;
  endtask
  always_ff @(posedge clk) begin
    automatic logic t;
    t <= d;
    q <= t;
  end
  always_ff @(posedge clk) begin
    static logic t;
    t <= d;
    r <= t;
  end
  always_ff @(posedge clk) load(d, s);
endmodule
```

Reports:

```text
E-AUTOMATIC-NONBLOCKING 3:5 nonblocking assignment to the automatic variable 'y'
E-AUTOMATIC-NONBLOCKING 7:5 nonblocking assignment to the automatic variable 't'
```

## `E-CONST-ASSIGN`

Assignment to a parameter, genvar or enum constant, error.

Example, `tests/fixtures/elab/error_const_assign.sv`:

```systemverilog
module child (output logic [3:0] o);
  assign o = 4'd1;
endmodule
module top #(parameter P = 1) (input logic a, output logic y, z, z2, output logic [1:0] w);
  localparam logic [3:0] L = 2;
  enum logic {IDLE, RUN} state;
  function logic f(input logic x);
    L = 4'd3;
    return x;
  endfunction
  task set(output logic [3:0] o);
    o = 4'd1;
  endtask
  assign L[0] = a;
  always_comb begin
    P = a;
    y = f(a);
  end
  always_comb {IDLE, state} = {a, a};
  always_comb set(L);
  child u (.o(L));
  buf (P, a);
  initial P++;
  always_comb for (L = 0; L < 2; L++) z = a;
  for (genvar g = 0; g < 2; g++) begin : b
    always_comb begin
      w[g] = a;
      g = 3;
    end
  end
// ...
```

Reports:

```text
E-CONST-ASSIGN 8:5 assignment to constant 'L'
E-CONST-ASSIGN 14:10 assignment to constant 'L'
E-CONST-ASSIGN 16:5 assignment to constant 'P'
E-CONST-ASSIGN 19:16 assignment to constant 'IDLE'
E-CONST-ASSIGN 20:19 assignment to constant 'L'
E-CONST-ASSIGN 21:15 assignment to constant 'L'
E-CONST-ASSIGN 22:8 assignment to constant 'P'
E-CONST-ASSIGN 23:11 assignment to constant 'P'
E-CONST-ASSIGN 24:20 assignment to constant 'L'
E-CONST-ASSIGN 28:7 assignment to constant 'g'
```

## `E-NOT-TARGET`

Assignment to an expression or a literal, error.

Example, `tests/fixtures/elab/error_not_target.sv`:

```systemverilog
module leaf (output logic [3:0] o, inout wire supply);
  assign o = 4'd1;
endmodule
module top (input logic [3:0] a, b, output wire [3:0] y);
  assign a + b = y;
  leaf u (.o(4'd3), .supply(1'b1));
endmodule
```

Reports:

```text
E-NOT-TARGET 5:10 'a + b' cannot be assigned
E-NOT-TARGET 6:14 '4'd3' cannot be assigned
```

## `E-VOID-RETURN`

Return with a value from a void function, error.

Example, `tests/fixtures/elab/error_void_return.sv`:

```systemverilog
module top (input int a, output int y);
  function void show(int x);
    if (x < 0) return;
    return x;
  endfunction
  function int twice(int x);
    return 2 * x;
  endfunction
  assign y = twice(a);
endmodule
```

Reports:

```text
E-VOID-RETURN 4:5 void function 'show' returns a value
```

## `E-WIDTH-LIMIT`

Dimension, packed type or replication wider than 2^24 - 1 bits, error.

Example, `tests/fixtures/elab/error_width_limit.sv`:

```systemverilog
module top (output logic y);
  logic [(1 << 24) - 1:0] wide;
  logic [4095:0][4095:0] square;
  typedef struct packed { logic [(1 << 23) - 1:0] a, b, c; } wide_t;
  wide_t record;
  logic [7:0] fine;
  assign wide = '1;
  assign y = fine[0];
endmodule
```

Reports:

```text
E-WIDTH-LIMIT 2:9 dimension [16777215:0] has 16777216 elements, more than 16777215
E-WIDTH-LIMIT 3:3 packed type is wider than 16777215 bits
E-WIDTH-LIMIT 4:11 packed type is wider than 16777215 bits
```

## `E-ELAB-LIMIT`

Instance array, generate loop, structure, let, constant array, constant function or design over the supported size, error.

Example, `tests/fixtures/elab/error_const_function_array_limit.sv`:

```systemverilog
module top;
  function automatic logic [7:0] last(int n);
    logic [7:0] m [0:n];
    for (int i = 0; i <= n; i++) m[i] = i[7:0];
    return m[n];
  endfunction
  localparam logic [7:0] FITS = last(4999);
  localparam logic [7:0] OVER = last(70000);
endmodule
```

Reports:

```text
E-ELAB-LIMIT 3:17 array 'm' of a constant function has 70001 elements, more than 65536
```

## `E-GENVAR-REPEAT`

Generate loop whose genvar has the same value twice, error.

Example, `tests/fixtures/elab/error_genvar_repeat.sv`:

```systemverilog
module top (output logic y);
  for (genvar i = 0; i < 8; i = i * 2) begin : stuck
    wire w;
  end
  for (genvar i = 0; i < 4; i = (i + 1) % 3) begin : around
    wire w;
  end
  assign y = 1'b0;
endmodule
```

Reports:

```text
E-GENVAR-REPEAT 2:3 genvar 'i' has the value 0 more than once
E-GENVAR-REPEAT 5:3 genvar 'i' has the value 0 more than once
```

## `E-RECURSIVE-INST`

Unbounded recursive instantiation, error.

Example, `tests/fixtures/elab/error_recursive_instantiation.sv`:

```systemverilog
module tree #(parameter int D = 2) (input logic a, output logic y);
  if (D > 0) begin : g
    tree #(.D(D - 1)) u (.a(a), .y(y));
  end else begin : g_leaf
    assign y = ~a;
  end
endmodule

module self_inst (input logic a, output logic y);
  self_inst u (.a(a), .y(y));
endmodule

module top (input logic a, output logic y0, y1);
  tree #(.D(3)) u_ok  (.a(a), .y(y0));
  self_inst     u_bad (.a(a), .y(y1));
endmodule
```

Reports:

```text
E-RECURSIVE-INST 10:13 instantiation of 'self_inst' recurses without end
```

## `E-RECURSIVE-DEF`

Let, default argument or type in a function header that needs itself, error.

Example, `tests/fixtures/elab/error_recursive_definitions.sv`:

```systemverilog
module top (input logic a, output logic [6:0] y);
  let own = own;
  let twice(x) = other(x) ^ other(x);
  let other(x) = twice(x) ^ twice(x);
  let flip(x) = ~x;
  function logic [size(1):0] size(int x);
    return x;
  endfunction
  function logic wide(logic [wide(0) + wide(1):0] x);
    return x[0];
  endfunction
  function logic again(logic x = again() ^ again());
    return x ^ a;
  endfunction
  assign y[0] = own;
  assign y[1] = twice(a);
  assign y[2] = flip(flip(flip(a)));
  assign y[4:3] = size(1);
  assign y[5] = wide(1);
  always_comb y[6] = again();
endmodule
```

Reports:

```text
E-RECURSIVE-DEF 2:3 let 'own' uses itself
E-RECURSIVE-DEF 3:3 let 'twice' uses itself
E-RECURSIVE-DEF 6:3 result type of 'size' depends on itself
E-RECURSIVE-DEF 9:3 argument types of 'wide' depend on themselves
E-RECURSIVE-DEF 12:34 default value of argument 'x' uses itself
```

## `E-NOT-EXPANDED`

Dataflow of a design whose instances are not expanded, error.

Example, `tests/fixtures/dataflow/error_not_expanded.sv`:

```systemverilog
module inv (input logic a, output logic y);
  assign y = ~a;
endmodule

module top (input logic a, output logic y);
  inv u (.a(a), .y(y));
endmodule
```

Reports:

```text
E-NOT-EXPANDED 5:1 dataflow needs a design with expanded instances
```

## `W-DEFPARAM`

defparam used, warning.

Example, `tests/fixtures/elab/defparam_override.v`:

```systemverilog
module leaf #(parameter W = 4) (output [W-1:0] y);
  assign y = {W{1'b1}};
endmodule

module top (output [7:0] y0, output [3:0] y1);
  leaf u0 (.y(y0));
  leaf u1 (.y(y1));
  defparam u0.W = 8;
endmodule
```

Reports:

```text
W-DEFPARAM 8:12 defparam of 'u0.W' is deprecated; override the parameter in the instantiation
```

## `W-WIDTH-TRUNC`

Assignment truncates the value, warning.

Example, `tests/fixtures/elab/width_truncation.sv`:

```systemverilog
module top (input logic [15:0] a, output logic [7:0] y);
  assign y = a;
endmodule
```

Reports:

```text
W-WIDTH-TRUNC 2:10 assignment truncates 16-bit value to 8 bits
```

## `W-LITERAL-TRUNC`

Literal value does not fit its size, warning.

Example, `tests/fixtures/elab/literal_truncation.sv`:

```systemverilog
module top (output logic [7:0] y, z);
  localparam logic [7:0] P = 8'd300;
  localparam logic [7:0] Q = 8'd255;
  assign y = P;
  assign z = Q;
endmodule
```

Reports:

```text
W-LITERAL-TRUNC 2:30 literal 8'd300 does not fit in 8 bits
```

## `W-PORT-WIDTH`

Port connected with a different width, warning.

Example, `tests/fixtures/elab/port_width_mismatch.sv`:

```systemverilog
module leaf (input logic [7:0] a, output logic [7:0] y);
  assign y = ~a;
endmodule

module top (input logic [3:0] a, output logic [3:0] y, output logic [7:0] y_ok);
  leaf u_bad (.a(a), .y(y));
  leaf u_ok  (.a({4'h0, a}), .y(y_ok));
endmodule
```

Reports:

```text
W-PORT-WIDTH 6:15 port 'a' of 'u_bad' is 8 bits wide but is connected to 4 bits
W-PORT-WIDTH 6:22 port 'y' of 'u_bad' is 8 bits wide but is connected to 4 bits
```

## `W-SELECT-RANGE`

Constant select of bits or elements that do not exist, warning.

Example, `tests/fixtures/elab/select_outside.sv`:

```systemverilog
module top #(parameter int W = 8) (
  input logic en, input logic [7:0] a, input logic [0:3] up, input logic [3:0] mem [2], input logic [3:0] i,
  output logic [7:0] y, output logic [3:0] z, output logic [1:0] p, q, output logic [8:0] r
);
  logic [7:0] w;
  function automatic logic top_bit(input logic [7:0] x);
    if (W < 9) return x[0];
    return x[W];
  endfunction
  assign y[0] = a[8];
  assign y[1] = up[4];
  assign y[5:2] = mem[2];
  assign y[7:6] = a[W:W-1];
  assign z = a[9 -: 4];
  assign p[0] = W > 8 ? a[W] : a[0];
  assign p[1] = (W > 8 && a[8]) | a[i] | top_bit(a);
  assign r = a[0 +: 9];
  always_comb begin
    w = '0;
    w[8] = a[0];
    if (W > 8) w[W] = a[1];
    for (int k = 0; k < 8; k++) if (k > 0 && en) w[k - 1] = a[k];
    for (int k = 0; k < 16; k++) begin
      if (k == 8) break;
      w[k] = a[k];
    end
  end
  always_comb begin
    q = '0;
    for (int k = 0; k < i; k++) q[k] = a[k];
// ...
```

Reports:

```text
W-SELECT-RANGE 10:17 'a[8]' is outside [7:0]
W-SELECT-RANGE 11:17 'up[4]' is outside [0:3]
W-SELECT-RANGE 12:19 'mem[2]' is outside [0:1]
W-SELECT-RANGE 13:19 'a[W:W-1]' is partly outside [7:0]
W-SELECT-RANGE 14:14 'a[9 -: 4]' is partly outside [7:0]
W-SELECT-RANGE 17:14 'a[0 +: 9]' is partly outside [7:0]
W-SELECT-RANGE 20:5 'w[8]' is outside [7:0]
```

## `W-CONST-COMPARE`

Comparison with a constant that has the same result for every value, warning.

Example, `tests/fixtures/elab/comparison_unknown.sv`:

```systemverilog
module top (input logic [3:0] a, input logic en, output logic [2:0] bad, output logic [3:0] good);
  localparam logic [3:0] ANY = 4'b1??0;
  assign bad[0] = a == 4'b1x00;
  assign bad[1] = ANY != a;
  assign bad[2] = en && a == 'z;
  assign good[0] = a ==? 4'b1x00;
  assign good[1] = a inside {4'b1?0?};
  assign good[2] = a === 4'bzzzz;
  assign good[3] = 1'b0 && a == 'x;
endmodule
```

Reports:

```text
W-CONST-COMPARE 3:19 comparison is never true, as '4'b1x00' has x or z bits
W-CONST-COMPARE 4:19 comparison is never false, as 'ANY' has x or z bits
W-CONST-COMPARE 5:25 comparison is never true, as ''z' has x or z bits
```

## `W-CASE-NEVER`

Case item that no value of the selector matches, warning.

Example, `tests/fixtures/elab/case_item_never.sv`:

```systemverilog
module top #(parameter bit BIG = 0) (
  input logic [1:0] sel, input logic signed [1:0] s, input logic [3:0] v, input logic a,
  output logic [7:0] y
);
  localparam logic [3:0] FAR = 4'd9, LOAD = 4'b1??0;
  always_comb
    case (sel)
      00: y[0] = 1'b0;
      01: y[0] = a;
      10: y[0] = 1'b1;
      default: y[0] = !a;
    endcase
  always_comb case (v) 4'b1?0?: y[1] = a; LOAD: y[1] = 1'b1; default: y[1] = 1'b0; endcase
  always_comb casez (v) 4'b1?0?: y[2] = a; 4'b0x0?: y[2] = 1'b1; default: y[2] = 1'b0; endcase
  always_comb case (s) -1: y[3] = a; 2: y[3] = 1'b1; default: y[3] = 1'b0; endcase
  always_comb case (sel) -1: y[4] = a; default: y[4] = 1'b0; endcase
  always_comb casex (v) 4'b1x0?: y[5] = a; default: y[5] = 1'b0; endcase
  always_comb case (v) 4'b1x0?: y[7] = a; default: y[7] = 1'b0; endcase
  always_comb
    case (sel)
      FAR: y[6] = a;
      2'bxx: y[6] = 1'bx;
      default: if (BIG) case (sel) 7: y[6] = a; endcase else y[6] = 1'b0;
    endcase
endmodule
```

Reports:

```text
W-CASE-NEVER 10:7 case item '10' is never chosen, as the selector is from 0 to 3
W-CASE-NEVER 13:24 case item '4'b1?0?' is never chosen, as only 'casez' lets its x or z bits match any value
W-CASE-NEVER 13:43 case item 'LOAD' is never chosen, as only 'casez' lets its x or z bits match any value
W-CASE-NEVER 14:44 case item '4'b0x0?' is never chosen, as only 'casex' lets its x or z bits match any value
W-CASE-NEVER 15:38 case item '2' is never chosen, as the selector is from -2 to 1
W-CASE-NEVER 16:26 case item '-1' is never chosen, as the selector is from 0 to 3
W-CASE-NEVER 18:24 case item '4'b1x0?' is never chosen, as only 'casex' lets its x or z bits match any value
```

## `W-COND-COVERED`

Condition of an else if or ?: chain that repeats an earlier one, warning.

Example, `tests/fixtures/elab/repeated_condition.sv`:

```systemverilog
module top (
  input logic a, b, c, input logic [3:0] w, x, y, z,
  output logic [3:0] q, r, s, t
);
  always_comb
    if (a) q = w;
    else if (b && c) q = x;
    else if ((a)) q = y;
    else q = z;
  assign r = a ? w : b ? x : ((b) ? y : z);
  always_comb
    case (1'b1)
      a: s = w;
      b: s = x;
      a, c: s = y;
      default: s = z;
    endcase
  always_comb begin
    if (a) t = w;
    else if (b) begin
      if (a) t = x;
      else t = y;
    end else t = !a ? z : x;
    if (a) t = t + 4'd1;
  end
endmodule
```

Reports:

```text
W-COND-COVERED 8:15 condition 'a' is never true here, as an earlier one is the same
W-COND-COVERED 10:32 condition 'b' is never true here, as an earlier one is the same
```

## `W-SAME-OPERANDS`

Operator with the same operand twice, warning.

Example, `tests/fixtures/elab/repeated_operand.sv`:

```systemverilog
`define MAX(a, b) ((a) > (b) ? (a) : (b))
`define LOW 8'h0f
`define ALSO 8'h0f
module inv (input logic a, output logic y);
  assign y = !a;
endmodule
module top #(parameter int N = 0) (
  input logic [7:0] a, b, tag, output logic [4:0] bad, output logic [9:0] good
);
  function logic f(input logic p, q);
    return p && q && p;
  endfunction
  assign bad[0] = (a[0] & b[0]) | (a[1] & b[1]) | (a[1]&b[1] /* a[2] */);
  assign bad[1] = tag == (tag);
  assign bad[2] = f(a[0], b[0]);
  always_comb begin
    automatic logic [7:0] sum = a + b;
    bad[4] = sum[0] ^ sum[1] ^ sum[0];
  end
  inv u (.a(a[1] ^ b[1] ^ a[1]), .y(bad[3]));
  for (genvar i = 0; i < 4; i++) begin : g
    assign good[i] = a[i] ^ a[N];
  end
  assign good[4] = N == N;
  assign good[5] = `MAX(a, a) == b;
  assign good[6] = (a & `LOW) == 0 || (a & `ALSO) == 0;
  assign good[7] = a[0] & b[0] | a[0] & b[1];
  assign good[8] = f(a[0], 1'b1) ^ f(a[0], 1'b1);
  assign good[9] = a - b == b - a;
endmodule
```

Reports:

```text
W-SAME-OPERANDS 11:22 'p' is an operand of '&&' more than once
W-SAME-OPERANDS 13:52 'a[1]&b[1]' is an operand of '|' more than once
W-SAME-OPERANDS 14:27 'tag' is an operand of '==' more than once
W-SAME-OPERANDS 18:32 'sum[0]' is an operand of '^' more than once
W-SAME-OPERANDS 20:27 'a[1]' is an operand of '^' more than once
```

## `W-SIGN-LOST`

Signed operand that an unsigned one keeps from being extended or compared with its sign, warning.

Example, `tests/fixtures/elab/signed_unsigned_mix.sv`:

```systemverilog
module top (
  input  logic signed [7:0]  s,
  input  logic        [7:0]  u,
  output logic               lt_mixed, lt_signed,
  output logic signed [15:0] ext
);
  assign lt_mixed  = s < u;
  assign lt_signed = s < $signed(u);
  assign ext       = s;
endmodule
```

Reports:

```text
W-SIGN-LOST 7:22 's' loses its sign in an unsigned expression
```

## `N-IMPLICIT-NET`

Implicit net created, note.

Example, `tests/fixtures/elab/implicit_net.v`:

```systemverilog
module leaf (input a, output y);
  assign y = a;
endmodule

module top (input a, output y);
  leaf u0 (.a(a),   .y(mid));
  leaf u1 (.a(mid), .y(y));
endmodule
```

Reports:

```text
N-IMPLICIT-NET 6:24 implicit net 'mid' declared
```

## `N-BLACKBOX`

Undefined module treated as a black-box cell, note.

Example, `tests/fixtures/elab/netlist_blackbox.v`:

```systemverilog
module top (clk, a, b, y);
  input clk;
  input a;
  input b;
  output y;
  wire _0_;
  wire _1_;
  sky130_fd_sc_hd__nand2_1 _2_ (.A(a), .B(b), .Y(_0_));
  sky130_fd_sc_hd__inv_1   _3_ (.A(_0_), .Y(_1_));
  sky130_fd_sc_hd__dfxtp_1 _4_ (.CLK(clk), .D(_1_), .Q(y));
endmodule
```

Reports:

```text
N-BLACKBOX 8:28 undefined module 'sky130_fd_sc_hd__nand2_1' is treated as a black box
N-BLACKBOX 9:28 undefined module 'sky130_fd_sc_hd__inv_1' is treated as a black box
N-BLACKBOX 10:28 undefined module 'sky130_fd_sc_hd__dfxtp_1' is treated as a black box
```

## `N-UNCONNECTED`

Input port left unconnected, note.

Example, `tests/fixtures/elab/unconnected_input.sv`:

```systemverilog
module leaf (input logic a, input logic en, output logic y);
  assign y = a & en;
endmodule

module top (input logic a, output logic y0, y1);
  leaf u_empty   (.a(a), .en(), .y(y0));
  leaf u_missing (.a(a), .y(y1));
endmodule
```

Reports:

```text
N-UNCONNECTED 6:8 input 'en' of 'u_empty' is unconnected
N-UNCONNECTED 7:8 input 'en' of 'u_missing' is unconnected
```

## `W-MULTI-DRIVER`

Same bits driven by more than one driver, warning.

Example, `tests/fixtures/dataflow/multi_driver_bits.sv`:

```systemverilog
module top (input logic [63:0] a, output wire [63:0] y, z);
  assign y[31:0] = a[31:0];
  assign y[63:31] = a[63:31];
  assign z = a;
  assign z = ~a;
endmodule
```

Reports:

```text
W-MULTI-DRIVER 3:10 'top.y[31]' has more than one driver
W-MULTI-DRIVER 5:10 'top.z' has more than one driver
```

## `W-LATCH-INFERRED`

Latch inferred from incomplete assignment, warning.

Example, `tests/fixtures/dataflow/case_attribute_off.sv`:

```systemverilog
module top (input logic [1:0] s, input logic a, b, output logic x, y);
  always @*
    (* full_case = 0 *) case (s)
      2'd0: x = a;
      2'd1: x = b;
    endcase
  always @*
    (* full_case = 1, parallel_case *) case (s)
      2'd0: y = a;
      2'd1: y = b;
    endcase
endmodule
```

Reports:

```text
W-LATCH-INFERRED 2:3 latch inferred for 'top.x'
```

## `W-COMB-LOOP`

Combinational loop, warning.

Example, `tests/fixtures/dataflow/combinational_loop.sv`:

```systemverilog
module top (input logic a, output logic y);
  logic loop_p, loop_q;
  assign loop_p = a & loop_q;
  assign loop_q = ~loop_p;
  assign y = loop_q;
endmodule
```

Reports:

```text
W-COMB-LOOP 3:10 combinational loop through 'top.loop_p', 'top.loop_q'
```

## `W-CASE-COVERED`

Case item that is never chosen, as an earlier one covers it, warning.

Example, `tests/fixtures/dataflow/case_covered_function.sv`:

```systemverilog
module top (input logic [1:0] s, output logic [1:0] y);
  function automatic logic [1:0] f(input logic [1:0] s);
    case (s)
      2'd0: f = 1;
      2'd1: f = 2;
      2'd0: f = 3;
      default: f = 0;
    endcase
  endfunction
  assign y = f(s);
endmodule
```

Reports:

```text
W-CASE-COVERED 6:7 an earlier case item covers '2'b0'
```

## `W-SENSITIVITY`

Sensitivity list without a signal that the block reads, warning.

Example, `tests/fixtures/dataflow/sensitivity_list_expression.sv`:

```systemverilog
module top (
  input logic a, b, input logic [3:0] v,
  output logic either, both, same, joined, other
);
  always @(a | b) either = a ^ b;
  always @(a or b) both = a ^ b;
  always @(a | b) same = !(a | b);
  always @({a, b}, ~v[0]) joined = a ^ b ^ v[0];
  always @(v == 4'd3 or a) other = v == 4'd3 ? a : v[0];
endmodule
```

Reports:

```text
W-SENSITIVITY 5:3 sensitivity list has 'a', 'b' only in an expression, which may not change with it
W-SENSITIVITY 9:3 sensitivity list has 'v' only in an expression, which may not change with it
```

## `W-READ-FIRST`

Combinational block that reads bits before it assigns them, warning.

Example, `tests/fixtures/dataflow/read_before_write.sv`:

```systemverilog
module top (
  input  logic a, b, s, input logic [3:0] w,
  output logic x, y, z, late, tail, held, nba, out, output logic [3:0] chain, sum, moved
);
  logic early, kept, next, last, only;
  always_comb begin
    early = ~b;
    x = a & early;
    y = a & late;
    late = ~b;
  end
  always @* begin
    sum = {3'b0, tail} + w;
    tail = ^w;
  end
  always_comb begin
    chain[0] = a;
    for (int i = 1; i < 4; i++) chain[i] = chain[i-1] & w[i];
  end
  always_comb begin
    if (s) kept = a;
    held = kept;
  end
  always @* begin
    nba <= last;
    last <= a;
  end
  always_comb begin
    next = b;
    if (s) next = a;
// ...
```

Reports:

```text
W-READ-FIRST 6:3 block reads 'late', which it assigns later, so a simulator uses the old value
W-READ-FIRST 12:3 block reads 'tail', which it assigns later, so a simulator uses the old value
W-READ-FIRST 38:3 block reads 'moved[2:1]', which it assigns later, so a simulator uses the old value
```

## `W-RACE`

Blocking assignment that another block reads on the same clock edge, warning.

Example, `tests/fixtures/dataflow/blocking_race.sv`:

```systemverilog
module top (input logic clk, input logic [3:0] d, output logic [3:0] q, r, s, t, u);
  logic [3:0] a, b, c, own, mem [2];
  integer i;
  always @(posedge clk) begin
    a = d;
    b <= d;
    c = d;
    own = d;
    s <= own;
    mem[d[0]] = d;
    for (i = 0; i < 4; i = i + 1) t[i] <= d[3 - i];
  end
  always @(posedge clk) begin
    q <= a & b;
    if (mem[0][0]) u <= d;
    for (i = 0; i < 4; i = i + 1) r[i] <= d[i];
  end
  logic [3:0] late;
  always @(negedge clk) late <= c;
endmodule
```

Reports:

```text
W-RACE 5:5 another block reads 'a' on the clock edge that assigns it with '='
W-RACE 10:5 another block reads 'mem' on the clock edge that assigns it with '='
```

## `W-RESET-STYLE`

Asynchronous edge that loads a register as its clock does, warning.

Example, `tests/fixtures/dataflow/reset_style.sv`:

```systemverilog
module top (
  input  logic clk, rst_n, rst, load, d, e,
  output logic q, outside, opposite, unclear, loaded, last, fixed, both, mixed, beside, step, done
);
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) q <= 1'b0;
    else q <= d;
    outside <= e;
    fixed <= 1'b1;
  end
  always_ff @(posedge clk or negedge rst)
    if (rst) opposite <= 1'b0;
    else opposite <= d;
  always_ff @(posedge clk or posedge rst) unclear <= d;
  always_ff @(posedge clk or posedge load)
    if (load) loaded <= e;
    else loaded <= d;
  always_ff @(posedge clk or negedge rst_n) begin
    last <= d;
    if (rst_n == 1'b0) last <= 1'b0;
  end
  always_ff @(posedge clk or posedge rst or posedge load)
    if (rst & load) both <= 1'b0;
    else both <= d;
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n || e) mixed <= 1'b0;
    else mixed <= d;
    beside <= e;
  end
  always_ff @(posedge clk or negedge rst_n)
// ...
```

Reports:

```text
W-RESET-STYLE 5:3 negedge 'rst_n' loads 'outside' like the clock
W-RESET-STYLE 11:3 negedge 'rst' loads 'opposite', which only its other level resets
W-RESET-STYLE 14:3 each of posedge 'clk', posedge 'rst' loads 'unclear' like a clock
W-RESET-STYLE 22:3 posedge 'load' loads 'both' like the clock
W-RESET-STYLE 22:3 posedge 'rst' loads 'both' like the clock
W-RESET-STYLE 25:3 each of posedge 'clk', negedge 'rst_n' loads 'beside' like a clock
```

## `W-RESET-HOLD`

Register that the asynchronous reset of its block leaves out, warning.

Example, `tests/fixtures/dataflow/reset_incomplete.sv`:

```systemverilog
module fifo (
  input  logic clk, rst_n, push, pop, input logic [7:0] d, output logic [7:0] q
);
  logic [7:0] mem [4];
  logic [1:0] head, tail;
  logic [7:0] pushed = 0;
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) head <= '0;
    else begin
      if (push) begin
        mem[head] <= d;
        head <= head + 1'b1;
        pushed <= pushed + 1'b1;
      end
      if (pop) tail <= tail + 1'b1;
    end
  always_ff @(posedge clk) q <= mem[tail] ^ pushed;
endmodule
module top (
  input logic clk, rst_n, push, pop, input logic [7:0] d, output logic [7:0] q, r, s
);
  fifo a (.*);
  fifo b (.q(r), .*);
  logic valid;
  always_ff @(posedge clk)
    if (!rst_n) valid <= 1'b0;
    else begin
      valid <= push;
      s <= valid ? d : s;
    end
// ...
```

Reports:

```text
W-RESET-HOLD 7:3 reset on negedge 'rst_n' leaves 'tail' unchanged, so it acts as an enable
```

## `W-INIT-ONCE`

Initializer that runs only once where it looks like logic, warning.

Example, `tests/fixtures/dataflow/initializer_once.sv`:

```systemverilog
module top (input logic clk, a, b, output logic x, y, z);
  parameter int N = 3;
  logic t = a & b;
  wire u = a & b;
  logic unused = a;
  int n = N, m = n + 1;
  logic r = a;
  assign x = t;
  assign y = u;
  always_ff @(posedge clk) r <= m > 2;
  assign z = r;
endmodule
```

Reports:

```text
W-INIT-ONCE 3:9 initializer of variable 'top.t' runs only once, it does not follow 'top.a', 'top.b'
```

## `W-LOOP-UNROLL`

Loop whose iterations are not known, warning.

Example, `tests/fixtures/dataflow/constants_not_followed.sv`:

```systemverilog
module top (input logic [3:0] a, b, c, output logic [3:0] ones, y);
  always_comb begin
    logic [3:0] left;
    ones = '0;
    left = a ^ c;
    while (left != 0) begin
      ones = ones + left[0] + b;
      left = left >> 1;
    end
  end
  assign y = a & b;
endmodule
```

Reports:

```text
W-LOOP-UNROLL 6:5 loop cannot be unrolled, the values it assigns are unknown
```

## `W-UNFOLLOWED`

Construct whose effect the dataflow does not have, or has only in part, warning.

Example, `tests/fixtures/dataflow/block_variable_procedures.sv`:

```systemverilog
module leaf (input logic a);
  initial begin : i logic t; t = 1; end
  if (1) begin : g initial begin : j logic [1:0] t; logic k; t = 1; k = 0; end end
endmodule
module top (input logic a, output logic x, y);
  leaf u (.a);
  assign x = u.i.t;
  assign y = u.g.j.t[0] ^ u.g.j.k;
endmodule
```

Reports:

```text
W-UNFOLLOWED 7:14 'u.i.t' is not followed, its value is unknown
W-UNFOLLOWED 8:14 'u.g.j.t[0]' is not followed, its value is unknown
W-UNFOLLOWED 8:27 'u.g.j.k' is not followed, its value is unknown
```

## `W-READMEM`

Memory contents file that cannot be read, or text in it that is not an address or a word, warning.

Example, `tests/fixtures/elab/readmem_missing_file.sv`:

```systemverilog
module top (input logic [1:0] ad, output logic [7:0] q);
  logic [7:0] m [4];
  initial $readmemh("data/no_such_file.hex", m);
  assign q = m[ad];
endmodule
```

Reports:

```text
W-READMEM 3:11 cannot read memory file 'data/no_such_file.hex'
```

## `W-UNDRIVEN`

Signal, or bits of one, read but never driven, warning.

Example, `tests/fixtures/dataflow/undriven_bits.sv`:

```systemverilog
module top (input logic [3:0] a, input logic i, output logic x, y, z, w);
  logic [7:0] part, set;
  logic [1:0][3:0] lanes;
  struct packed { logic valid; logic [2:0] tag; } entry;
  assign part[3:0] = a;
  assign lanes[0] = a;
  assign entry.tag = a[2:0];
  initial set[7:4] = 4'd9;
  assign set[3:0] = a;
  assign x = part[2] & part[5];
  assign y = lanes[i][0];
  assign z = entry.valid;
  assign w = ^set;
endmodule
```

Reports:

```text
W-UNDRIVEN 2:15 'top.part[5]' is read but never driven
W-UNDRIVEN 3:20 'top.lanes[1]' is read but never driven
W-UNDRIVEN 4:51 'top.entry.valid' is read but never driven
```

## `N-UNUSED`

Signal driven but never read, note.

Example, `tests/fixtures/dataflow/unused_signal.sv`:

```systemverilog
module top (input logic a, b, output logic y);
  logic never_read;
  assign never_read = a | b;
  assign y = a & b;
endmodule
```

Reports:

```text
N-UNUSED 2:9 'top.never_read' is driven but never read
```

## `E-EMIT-UNSUPPORTED`

Construct the elaborated Verilog output cannot represent, error.

Example, `tests/fixtures/codegen/emit_error_copy_type.sv`:

```systemverilog
interface holder #(parameter type T = logic);
  T value;
endinterface

module top (input logic go, input logic [1:0] d, output logic [1:0] n, m, p);
  typedef enum logic [1:0] {IDLE, RUN, DONE} state_t;
  state_t state, chosen;
  holder #(.T(state_t)) h ();
  struct { logic [1:0] v; } x, y;
  struct packed { logic [1:0] v; } a, b;
  assign h.value = go ? RUN : IDLE;
  assign state = h.value;
  always_comb chosen = go ? h.value : DONE;
  assign x.v = d;
  assign y = x;
  assign a.v = d;
  assign b = a;
  assign n = state ^ chosen;
  assign m = y.v;
  assign p = b.v;
endmodule
```

Reports:

```text
E-EMIT-UNSUPPORTED 12:18 'value' has the type of an enum that 'holder' does not declare
E-EMIT-UNSUPPORTED 13:29 'value' has the type of an enum that 'holder' does not declare
E-EMIT-UNSUPPORTED 15:14 'y' and 'x' have an unpacked structure type without a name
```

## `E-RTLIL-UNSUPPORTED`

Construct the RTLIL output cannot represent, error.

Example, `tests/fixtures/codegen/rtlil_error_clock_edges.sv`:

```systemverilog
module top (input logic clk, scan_clk, a_n, b_n, d, output logic two, both, either, edges);
  always @(posedge clk or posedge scan_clk) two <= d;
  always @(edge clk) both <= d;
  always @(posedge clk or negedge clk) either <= d;
  always @(posedge clk or negedge a_n or negedge b_n)
    if (!a_n) edges <= 1'b0;
    else edges <= d;
endmodule
```

Reports:

```text
E-RTLIL-UNSUPPORTED 2:3 a register with more than one clock edge has no rtlil form
E-RTLIL-UNSUPPORTED 3:3 a register with more than one clock edge has no rtlil form
E-RTLIL-UNSUPPORTED 4:3 a register with more than one clock edge has no rtlil form
E-RTLIL-UNSUPPORTED 5:3 a register with more than one clock edge has no rtlil form
```
