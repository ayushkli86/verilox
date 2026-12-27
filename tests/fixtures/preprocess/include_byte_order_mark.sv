// @test: preprocess
// @desc: a byte order mark at the start of a file is white space
// @lrm: 22.4, 5.3
// @include: inc
`include "byte_order_mark.svh"
module m;
  localparam int A = `MARKED;
endmodule
