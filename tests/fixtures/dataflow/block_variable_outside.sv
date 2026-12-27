// @test: dataflow
// @desc: a variable of a named block that is read from outside is reported as not followed
// @lrm: VLX-DATAFLOW, 23.6
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic [3:0] a, output logic [3:0] y, z);
  always_comb begin : b
    logic [3:0] t;
    t = a ^ 4'd3;
    y = t;
  end
  assign z = b.t;
endmodule
