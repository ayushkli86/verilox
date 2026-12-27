// @test: dataflow
// @desc: a real constant alone is rounded into its target; in an expression with a signal it is reported as not followed
// @lrm: VLX-DATAFLOW, 6.20, 11.3
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top #(parameter real GAIN = 1.4) (input logic [7:0] a, output logic [7:0] y, z);
  assign y = GAIN * 10;
  assign z = a * GAIN;
endmodule
