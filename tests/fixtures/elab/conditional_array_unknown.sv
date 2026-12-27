// @test: elab
// @desc: with an unknown condition, the elements in which two constant arrays differ get the default of their type
// @lrm: 11.4.11
// @top: top
module top;
  typedef int ints_t [3];
  localparam logic X = 1'bx;
  localparam ints_t A = '{1, 2, 3}, B = '{1, 5, 3};
  localparam ints_t NAMES = X ? A : B;
  localparam ints_t PATTERNS = X ? '{1, 2, 3} : '{1, 5, 3};
endmodule
