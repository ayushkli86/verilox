// @test: codegen
// @desc: $countbits counts the bits equal to any of the control bits, constant or not; x and z match none
// @lrm: VLX-RTLIL, 20.9
// @top: top
module top (input logic [6:0] v, input logic c, output int ones, all, zeros, same);
  assign ones = $countbits(v, '1);
  assign all = $countbits(v, '0, '1);
  assign zeros = $countbits(v, 1'b0, 1'bx);
  assign same = $countbits(v, c);
endmodule
