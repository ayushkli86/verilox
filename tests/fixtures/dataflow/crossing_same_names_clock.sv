// @test: dataflow
// @desc: a bit named in same is a clock, so what it is gated with is an enable even when nothing uses the clock itself
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @same: top.clk, top.clk2
// @same: top.other
module top (input logic clk, clk2, other, en, d, output logic f, g, h);
  wire gated = clk & en;
  wire also = other & en;
  always_ff @(posedge gated) f <= d;
  always_ff @(posedge clk2) g <= f;
  always_ff @(posedge also) h <= g;
endmodule
