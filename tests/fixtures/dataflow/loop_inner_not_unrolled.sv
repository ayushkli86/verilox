// @test: dataflow
// @desc: an inner loop that turns out not to unroll leaves the constants of the loop around it alone
// @lrm: VLX-DATAFLOW, 9.6.2, 12.7.1
// @top: top
module top (input logic [1:0] a, output logic [1:0] y);
  logic [1:0] n;
  always_comb begin : all
    y = 0;
    for (int k = 0; k < 2; k++) begin
      n = 1;
      for (int j = 0; j < 1 || n > 2'd3; j++) begin
        n = a;
        if (n == 1) disable all;
      end
      y = y + 1;
    end
  end
endmodule
