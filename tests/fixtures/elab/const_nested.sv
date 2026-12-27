// @test: elab
// @desc: nested constant indexes, counts, bounds and widths are evaluated once for each level
// @lrm: 11.5.1, 11.4.12.1, 6.24
// @top: top
module top;
  localparam int T [4] = '{1, 2, 3, 0};
  localparam bit [7:0] V = 8'h01;
  localparam int INDEX = T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[T[0]]]]]]]]]]]]]]]]]]]]]]]];
  localparam int BOUND = V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(V[(0):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0]):0];
  localparam int COUNT = {({({({({({({({({({({({({({({({({({({({(1){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}}){1'b1}};
endmodule
