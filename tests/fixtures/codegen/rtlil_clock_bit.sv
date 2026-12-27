// @test: codegen
// @desc: the edge of a vector is the edge of its least significant bit
// @lrm: VLX-RTLIL, 9.4.2
// @top: top
module top (input logic [1:0] c, input logic [2:1] v, input logic a, b, d, output logic x, y, z);
  always_ff @(posedge c) x <= d;
  always_ff @(negedge v) y <= d;
  always_ff @(posedge {a, b}) z <= d;
endmodule
