// @test: dataflow
// @desc: variables in blocks of initial and final procedures of another module are not followed
// @lrm: VLX-DATAFLOW, 9.3.5, 23.6
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module leaf (input logic a);
  initial begin : i logic t; t = 1; end
  if (1) begin : g initial begin : j logic [1:0] t; logic k; t = 1; k = 0; end end
endmodule
module top (input logic a, output logic x, y);
  leaf u (.a);
  assign x = u.i.t;
  assign y = u.g.j.t[0] ^ u.g.j.k;
endmodule
