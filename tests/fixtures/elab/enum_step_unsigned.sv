// @test: elab
// @desc: next and prev of an enum take their step count as an unsigned int
// @lrm: 6.19, 13.4.3
// @top: top
module top;
  typedef enum logic [1:0] {A, B, C} e_t;
  localparam e_t V = B;
  localparam e_t NEXT = V.next(-3);          // 4294967293 steps: C
  localparam e_t PREV = V.prev(-3);          // A
  localparam e_t WIDE = V.next(64'h1_0000_0001);
endmodule
