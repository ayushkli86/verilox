// @test: codegen
// @desc: elaborated output keeps wand and wor nets
// @lrm: VLX-EMIT, 6.6.3
// @top: top
module top (input logic a, b, output logic y, z);
  wand n;
  wor [1:0] o;
  assign n = a, n = b;
  assign o = {a, b}, o = {b, 1'b0};
  assign y = n, z = ^o;
endmodule
