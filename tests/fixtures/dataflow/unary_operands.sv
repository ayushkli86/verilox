// @test: dataflow
// @desc: a unary operator or a select of the result of another unary operator is written with parentheses
// @lrm: VLX-DATAFLOW, 11.4.9, 5.5
// @top: top
module top (input logic [7:0] x, input logic [2:0] i,
            output logic [3:0] part, inverted, reduced, output logic bit_i, odd, both, minus);
  logic [7:0] negative;
  assign negative = -x;
  always_comb begin
    logic [7:0] t;
    t = -x;
    part = t[7:4];
    bit_i = t[i];
  end
  assign inverted = ~|x;
  assign reduced = ~(|x);
  assign odd = ^(~x[1:0]);
  assign both = x[0] & &x;
  assign minus = !(-x);
endmodule
