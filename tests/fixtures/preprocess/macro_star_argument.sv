// @test: preprocess
// @desc: a star first or last in an argument list, and attributes in arguments
// @lrm: 22.5.1
`define OP(op, a, b) ((a) op (b))
`define APPLY(a, b, op) ((a) op (b))
`define ITEM(x) x
module top(input [3:0] a, output [3:0] y, z);
  assign y = `OP(*, a, 4'd3);
  assign z = `APPLY(a, 4'd3, *);
  `ITEM((* keep *) wire w;)
  `ITEM(always @( *) begin end)
endmodule
