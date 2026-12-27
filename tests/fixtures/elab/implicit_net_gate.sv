// @test: elab
// @desc: an undeclared name in the terminal list of a gate is an implicit net
// @lrm: 6.10, 28.3
// @top: top
module top (input logic a, b, output logic y);
  and (t, a, b);
  not u (y, t);
endmodule
