// @test: dataflow
// @desc: the indexes of a concatenation target are evaluated before any of its parts change
// @lrm: VLX-DATAFLOW, 10.4.1, 11.4.12
// @top: top
module top (input logic [7:0] a, b, output logic [7:0] y);
  logic i;
  logic [7:0] m [2];
  always_comb begin
    i = 0;
    m = '{a, b};
    {i, m[i]} = {1'b1, 8'h55};
    y = m[0];
  end
endmodule
