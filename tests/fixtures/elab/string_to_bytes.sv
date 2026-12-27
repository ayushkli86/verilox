// @test: elab
// @desc: a string literal fills an array of bytes from its left and leaves zeros in the rest
// @lrm: 5.9, 7.4
// @top: top
module top;
  localparam byte SAME [4] = "abcd";
  localparam byte LONGER [6] = "abc";
  localparam byte SHORTER [2:1] = "abc";
endmodule
