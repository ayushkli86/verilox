// @test: elab
// @desc: a select outside a constant is reported; its bits are x, or 0 when the constant has a 2-state type
// @lrm: 11.5.1, 7.4
// @top: top
// @expect: warning
// @diag: W-SELECT-RANGE
module top;
  localparam bit [7:0] B = 8'hff;
  localparam logic [7:0] L = 8'hff;
  localparam bit [3:0] T [2] = '{4'd9, 4'd8};
  localparam logic [3:0] B_PART = B[9:6];    // 0011
  localparam logic [3:0] L_PART = L[9:6];    // xx11
  localparam logic B_BIT = B[8];             // 0
  localparam logic L_BIT = L[8];             // x
  localparam logic [3:0] ELEMENT = T[2];     // 0
  localparam logic [3:0] INSIDE = T[1];
  localparam int N = 2;
  localparam logic [3:0] DEAD = N < 2 ? T[N] : 4'd5;
endmodule
