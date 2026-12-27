// @test: elab
// @desc: a predefined integer type matches the vector of its shape
// @lrm: 6.22.1, 6.23, 10.9.2
// @top: top
module top ();
  typedef bit signed b_t;
  typedef struct packed {bit signed [31:0] i; integer j; reg [63:0] t; b_t [1:0] b;} s_t;
  localparam bit INT = type(int) == type(bit signed [31:0]);
  localparam bit UNSIGNED = type(int unsigned) == type(bit [31:0]);
  localparam bit INTEGER = type(integer) == type(logic signed [31:0]);
  localparam bit TIME = type(time) == type(reg [63:0]);
  localparam bit SIGN = type(int) == type(bit [31:0]);
  localparam bit STATES = type(int) == type(integer);
  localparam bit RANGE = type(byte) == type(bit signed [0:7]);
  localparam s_t KEYS = '{int: 1, integer: 2, time: 3, b_t: 1, default: 0};
endmodule
