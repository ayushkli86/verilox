// @test: elab
// @desc: a signal of an unnamed generate block is not reached by the name the block has in tools; of a named block it is
// @expect: error
// @diag: E-UNDECLARED
// @lrm: 27.6
// @top: top
module top (input logic i, output logic a, b, c);
  if (1) begin
    logic t;
    assign t = ~i;
  end
  for (genvar k = 0; k < 2; k++) begin
    logic t;
    assign t = i;
  end
  if (1) begin : named
    logic t;
    assign t = i;
  end
  assign a = genblk1.t;
  assign b = genblk2[1].t;
  assign c = named.t;
endmodule
