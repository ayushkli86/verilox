// @test: dataflow
// @desc: the right side of a compound shift has its own width, one bit for '1; a pattern assigned to a packed slice keeps its elements
// @lrm: VLX-DATAFLOW, 11.4.1, 11.4.10, 5.7.1, 10.9
// @top: top
module top (input logic [7:0] b, input logic [3:0] a, output logic [7:0] y, z, output logic [31:0] q);
  logic [3:0][7:0] m;
  always_comb begin
    y = b;
    y <<= '1;
    z = b;
    z >>= '1;
    m = '0;
    m[2:1] = '{b, a};
  end
  assign q = m;
endmodule
