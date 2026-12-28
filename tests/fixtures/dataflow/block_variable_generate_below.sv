// @test: dataflow
// @desc: a variable of a named block in a generate block of another module is not followed
// @lrm: VLX-DATAFLOW, 9.3.5, 23.6
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module leaf (input logic a);
  if (1) begin : g
    always_comb begin : b logic t; t = !a; end
  end
endmodule
module top (input logic a, output logic y);
  leaf u (.a(a));
  assign y = u.g.b.t;
endmodule
