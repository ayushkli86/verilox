// @test: dataflow
// @desc: a loop whose step is a constant held in a variable unrolls
// @lrm: VLX-DATAFLOW, 12.7.1
// @top: top
module top (input logic [5:0] a, output logic [5:0] y);
  int by;
  always_comb begin
    by = 2;
    y = 0;
    for (int i = 0; i < 6; i = i + by) y[i] = a[i];
  end
endmodule
