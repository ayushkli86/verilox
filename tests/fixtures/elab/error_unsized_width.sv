// @test: elab
// @desc: an undeclared parameter in a width gives no further reports about widths
// @lrm: 6.10, 7.4.1
// @top: top
// @expect: error
// @diag: E-UNDECLARED
module top (input logic [W-1:0] a, input logic [7:0] b, output logic [W-1:0] y, output logic z);
  assign y = b;
  assign z = a[3] | (a > 8'd5);
endmodule
