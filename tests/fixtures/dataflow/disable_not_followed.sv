// @test: dataflow
// @desc: a disable of a block in another process is reported
// @lrm: VLX-DATAFLOW, 9.6.2
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic a, b, output logic x, y);
  always_comb begin : other
    x = a;
  end
  always_comb begin
    y = b;
    if (a) disable other;
  end
endmodule
