// @test: elab
// @desc: a non-ANSI port and its net or variable are signed when either declaration is
// @lrm: 23.2.2
// @top: top
module top(a, b, c, y, z);
  input signed [3:0] a;
  wire [3:0] a;
  wire [3:0] b;
  input signed [3:0] b;
  input [3:0] c;
  wire signed [3:0] c;
  output signed [3:0] y;
  reg [3:0] y;
  output [7:0] z;
  always @* y = a;
  assign z = b + c;
endmodule
