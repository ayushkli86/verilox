// @test: dataflow
// @desc: a variable of a fork block of another module is not followed
// @lrm: VLX-DATAFLOW, 9.3.2, 9.3.5, 23.6
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module leaf (input logic a);
  initial fork : f logic t; t = 1; join
endmodule
module top (input logic a, output logic x);
  leaf u (.a);
  assign x = u.f.t;
endmodule
