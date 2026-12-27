// @test: elab
// @desc: a path from $root names a signal of a top module
// @lrm: 23.3.1, 23.6
// @top: top
module leaf (output logic y);
  assign y = $root.top.g.w;
endmodule
module top (input logic a, output logic y);
  if (1) begin : g
    wire w = ~a;
  end
  leaf u (.y);
endmodule
