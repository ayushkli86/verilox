// @test: codegen
// @desc: rtlil of a cast to fewer bits keeps the sign the operands get from the whole expression
// @lrm: VLX-RTLIL, 6.24, 11.8
// @top: top
// @expect: warning
// @diag: W-SIGN-LOST
module top (input logic [7:0] u, input logic signed [7:0] three, input logic signed [1:0] s, output logic [3:0] mixed, product, shifted, all_signed);
  assign mixed = 4'(u ^ (three * s));
  assign product = 4'(u * (three + s));
  assign shifted = 4'(u | ((three * s) >>> 4));
  assign all_signed = 4'(three ^ (three * s));
endmodule
