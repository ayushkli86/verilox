// @test: elab
// @desc: a member that a structure does not have
// @lrm: 7.2
// @top: top
// @expect: error
// @diag: E-UNDECLARED
module top (input logic [1:0] a, output logic y, z);
  struct packed { logic p, q; } s;
  assign s = a, y = s.q, z = s.r;
endmodule
