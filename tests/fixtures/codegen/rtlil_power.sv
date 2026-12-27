// @test: codegen
// @desc: rtlil of a power gives the base a sign only for an exponent that can be negative, and then a zero bit in front of an unsigned base
// @lrm: VLX-RTLIL, 11.4.3
// @top: top
module top (
    input logic [2:0] a,
    input logic signed [2:0] n,
    input logic [3:0] u,
    output logic [7:0] two, three, square, inverse,
    output logic signed [7:0] sign
);
  assign two = 2 ** a;
  assign three = 3 ** a;
  assign square = u ** 2;
  assign inverse = u ** n;
  assign sign = (-1) ** n;
endmodule
