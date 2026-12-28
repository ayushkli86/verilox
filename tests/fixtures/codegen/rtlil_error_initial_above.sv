// @test: codegen
// @desc: rtlil reports a first value for a register of a module above, and one that is not constant
// @lrm: VLX-RTLIL, 9.2.1, 23.6
// @top: top
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
module leaf (input logic clk, output logic q);
  initial top.g = 1;
  always @(posedge clk) q <= ~q;
endmodule
module top (input logic clk, a, output logic y, z, w);
  logic g, h;
  always @(posedge clk) g <= ~g;
  always @(posedge clk) h <= ~h;
  initial h = a;
  leaf u (.clk, .q(y));
  assign z = g;
  assign w = h;
endmodule
