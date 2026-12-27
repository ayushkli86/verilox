// @test: elab
// @desc: only something that holds a value is assigned or connected to an output
// @lrm: 10.3.2, 11.4.1, 23.3.3
// @top: top
// @expect: error
// @diag: E-NOT-TARGET
module leaf (output logic [3:0] o, inout wire supply);
  assign o = 4'd1;
endmodule
module top (input logic [3:0] a, b, output wire [3:0] y);
  assign a + b = y;
  leaf u (.o(4'd3), .supply(1'b1));
endmodule
