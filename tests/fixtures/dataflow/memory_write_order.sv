// @test: dataflow
// @desc: a write at a run-time index is off when a later assignment sets the same bits, and wins over an earlier one
// @lrm: VLX-DATAFLOW, 10.4.2
// @top: top
module top (input logic clk, set, clr, input logic [1:0] i, output logic [3:0] v, w);
  always_ff @(posedge clk) begin
    if (set) v[i] <= 1'b1;
    if (clr) v <= '0;
  end
  always_ff @(posedge clk) begin
    if (clr) w <= '0;
    if (set) w[i] <= 1'b1;
  end
endmodule
