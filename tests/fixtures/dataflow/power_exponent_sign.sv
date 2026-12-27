// @test: dataflow
// @desc: a signed exponent is marked, as the operator does not say its sign, which is the one of the variable and not of what it was set to; fixed inputs settle a power and leave the sign of an exponent
// @lrm: VLX-DATAFLOW, 11.4.3
// @top: top
// @constant: top.m=5
// @constant: top.c=1
module top (
  input  logic [3:0] a,
  input  logic signed [2:0] n, m,
  input  logic [2:0] u,
  input  logic c,
  output logic signed [7:0] y, z, w, set_signed, set_unsigned, chosen
);
  assign y = a ** n;
  assign z = (-4'sd1) ** m;
  assign w = a ** u;
  always_comb begin
    logic signed [2:0] s;
    logic [2:0] p;
    s = 3'd7;
    p = $signed(u);
    set_signed = 1'b1 ** s + a ** s;
    set_unsigned = a ** p;
    if (!c) p = 1;
    chosen = a ** p;
  end
endmodule
