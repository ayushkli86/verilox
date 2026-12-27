// @test: codegen
// @desc: elaborated output writes real parameters as real literals, and infinite ones as divisions
// @lrm: VLX-EMIT, 5.7.2, 6.20
// @top: top
module top #(parameter real HALF = 0.5, parameter real WHOLE = 8) (output int y);
  localparam real LARGE = 1.0e100, SMALL = -2.5e-9;
  localparam real OVER = 1.0 / 0.0, UNDER = -1.0 / 0.0;
  assign y = HALF * WHOLE;
endmodule
