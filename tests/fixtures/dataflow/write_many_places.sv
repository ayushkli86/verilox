// @test: dataflow
// @desc: a combinational write that can reach over 64 places leaves an unknown value over all it depends on, W-UNFOLLOWED
// @expect: warning
// @diag: W-UNFOLLOWED
// @lrm: VLX-DATAFLOW, 11.5.1
// @top: top
module top (input logic [6:0] at, input logic [127:0] a, input logic d, output logic [127:0] y);
  always_comb begin
    y = a;
    y[at] = d;
  end
endmodule
