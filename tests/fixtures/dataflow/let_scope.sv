// @test: dataflow
// @desc: a let used in another let reads the signals around its own declaration, not the arguments of the other
// @lrm: 11.12
// @top: top
module top (input logic [3:0] a, b, output logic [3:0] y);
  let add(x) = x + b;
  let inner(b) = add(b);
  assign y = inner(a);
endmodule
