// @test: elab
// @desc: a generate block with an index that the loop does not have
// @lrm: 27.4, 23.6
// @top: top
// @expect: error
// @diag: E-UNDECLARED
module top (input logic a, output logic y);
  for (genvar i = 0; i < 2; i++) begin : g
    logic t;
    assign t = a;
  end
  assign y = g[2].t;
endmodule
