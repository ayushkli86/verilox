// @test: codegen
// @desc: an assignment of z alone writes nothing where a net has another driver or is an inout port
// @lrm: VLX-RTLIL, 6.6, 10.3
// @top: top
module top (input logic [1:0] a, b, output wire [3:0] y, output wire [1:0] z, inout wire io);
  assign y = {a, 2'bz};
  assign y = {2'bz, b};
  assign z = {1'bz, a[0]};
  assign io = 1'bz;
endmodule
