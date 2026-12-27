// @test: elab
// @desc: equal numbers of another width or sign are different values of an untyped parameter
// @lrm: 6.20.2, 11.8.1
// @top: top
module leaf #(parameter P = 1) (output logic [31:0] w, output logic neg);
  localparam int W = $bits(P);
  localparam bit NEG = (P - 6) < 0;
  assign w = W;
  assign neg = NEG;
endmodule

module top (output logic [31:0] w0, w1, w2, output logic n0, n1, n2);
  leaf #(8'd5)  u0 (w0, n0);
  leaf #(5)     u1 (w1, n1);
  leaf #(4'sd5) u2 (w2, n2);
endmodule
