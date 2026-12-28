// @test: dataflow
// @desc: a port expression of different directions with a variable is not followed
// @lrm: VLX-DATAFLOW, 23.2.2.1
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
// @diag: W-UNDRIVEN
module leaf (.q({c, d}));
  input c;
  output logic d;
  always_comb d = c;
endmodule
module top (inout [1:0] q);
  leaf u (.q(q));
endmodule
