// @test: elab
// @desc: a ?: with a constant condition needs the bits of the branch it takes, and a constant of another instance those of its value
// @expect: warning
// @diag: W-WIDTH-TRUNC
// @lrm: VLX-LINT, 11.4.11, 11.6, 23.6
// @top: top
module table3;
  localparam int T [2:0] = '{1, 300, 3};
endmodule

module top (input logic [7:0] a, input logic [2:0] b, output logic c, d, output logic [7:0] e, f, g);
  localparam int N = 1;
  table3 u ();
  assign c = N == 1 ? a[0] : b;
  assign d = N == 2 ? a[0] : b;
  assign e = u.T[0];
  assign f = u.T[1];
  assign g = u.T[2];
endmodule
