// @test: dataflow
// @desc: a port with an expression in the header of an old module is reported as not followed
// @lrm: VLX-DATAFLOW, 23.2.2.1
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
// @diag: W-UNDRIVEN
// @diag: W-PORT-WIDTH
module leaf (.p(a), .y(z));
  input [3:0] a;
  output z;
  assign z = ^a;
endmodule
module top (input [3:0] p, output y);
  leaf u (.p(p), .y(y));
endmodule
