// @test: dataflow
// @desc: conditions that end a loop are evaluated at the width of the wider operand
// @lrm: VLX-DATAFLOW, 11.6.1, 12.7.1, 12.8
// @top: top
module top (input logic [1:0] a, b, input logic [4:0] c, output logic [3:0] x, y, z);
  always_comb begin
    x = 0;
    y = 0;
    z = 0;
    for (int i = 0; i < a + b; i++) x = i[3:0];
    for (int i = 0; i < 2; i++) begin
      if (a + b == 5) y = 1;
      if (c[0]) break;
    end
    for (logic [3:0] i = 14; i != 0; i++) begin
      if (c < i + 4'd1) break;
      z = i;
    end
  end
endmodule
