// @test: elab
// @desc: a macro keeps the spaces and escapes of its text in quotes, pastes the text of a macro, and drops an empty argument
// @lrm: 22.5.1
// @top: top
`define SPACED(x) `"x   =`"
`define LINE(x) `"x\n`"
`define PREFIX foo
`define NAMED(n) `PREFIX``_``n
`define DECLARE(p) wire``p x = a;
module top (input logic a, output logic [31:0] y, output logic [15:0] w, output logic z);
  wire `NAMED(q) = ~a;
  `DECLARE()
  assign y = 32'(`SPACED(a));
  assign w = `LINE(a);
  assign z = foo_q ^ x;
endmodule
