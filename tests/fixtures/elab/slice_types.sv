// @test: elab
// @desc: a slice keeps the element type and has the selected range; equal structures from two declarations are different types
// @lrm: 7.4, 20.6, 6.22, 6.23
// @top: top
module top;
  typedef struct packed {logic a;} one_t;
  typedef struct packed {logic a;} other_t;
  logic [3:0][7:0] p;
  localparam int U [3:1] = '{3, 2, 1};
  localparam int SIZE = $size(p[2:1]), LEFT = $left(p[2:1]), INNER = $size(p[2:1], 2);
  localparam int UP = $left(p[1+:2]), DOWN = $right(p[3-:3]);
  localparam int ULEFT = $left(U[2:1]), BITS = $bits(p[2:1]);
  localparam int ATOM = $size(U, 2), HIGH = $high(U, 2);
  localparam bit SAME = type(one_t) == type(one_t);
  localparam bit DIFFERENT = type(one_t) == type(other_t);
  localparam bit SLICE = type(p[2:1]) == type(logic [2:1][7:0]);
endmodule
