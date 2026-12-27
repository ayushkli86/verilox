// @test: elab
// @desc: every copy of a literal that does not fit its size is reported at its place, also in a module nothing instantiates
// @lrm: 5.7.1
// @top: top
// @expect: warning
// @diag: W-LITERAL-TRUNC
`define TOO_BIG 4'd20
module unused (output logic [3:0] y);
  assign y = 4'd20;
endmodule

module top (output logic [3:0] a, b, c, d);
  assign a = 4'd20;
  assign b = 4'd20;
  assign c = `TOO_BIG;
  assign d = 4'd4;
endmodule
