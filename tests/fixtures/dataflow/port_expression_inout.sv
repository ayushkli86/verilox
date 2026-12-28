// @test: dataflow
// @desc: a port expression of inout ports, or of both directions, is not followed
// @lrm: VLX-DATAFLOW, 23.2.2.1
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
// @diag: W-UNDRIVEN
module pads(.p({a, b}), .q({c, d}));
  inout a, b;
  input c;
  output d;
  assign d = c;
endmodule
module top(inout [1:0] p, q);
  pads u (.p(p), .q(q));
endmodule
