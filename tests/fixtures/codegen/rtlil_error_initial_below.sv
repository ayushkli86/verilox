// @test: codegen
// @desc: rtlil reports an initial value that one module gives a register of another, and leaves the register alone
// @lrm: VLX-RTLIL, 9.2.1, 23.6
// @top: top
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
module leaf (input logic clk, input logic [3:0] a, output logic [3:0] q);
  logic [3:0] r, k;
  always_ff @(posedge clk) r <= r + a;
  assign q = r ^ k;
endmodule
module top (input logic clk, input logic [3:0] a, output logic [3:0] y);
  leaf u (.clk, .a, .q(y));
  initial u.r = 4'd3;
  initial u.k = 4'd5;
endmodule
