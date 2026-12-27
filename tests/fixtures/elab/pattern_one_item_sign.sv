// @test: elab
// @desc: one item alone in a pattern keeps its own sign for the operators in it
// @lrm: 10.9, 11.4.10, 11.8.1
// @top: top
module top (input logic signed [7:0] a, b, input logic [1:0] k, output logic signed [7:0] y, z, w);
  logic signed [7:0] m [1];
  struct {
    logic signed [7:0] f;
  } r;
  logic signed [7:0] q [1];
  assign m = '{a >>> 1}, y = m[0];
  assign r = '{f: a / b}, z = r.f;
  assign q = '{default: a >>> k}, w = q[0];
endmodule
