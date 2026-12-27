// @test: codegen
// @desc: rtlil keeps an array a memory when an initial block sets its words in a loop or one by one, beside other variables
// @lrm: VLX-RTLIL, 9.2.1, 7.4.6, 12.7.1
// @top: top
module top (input logic clk, we, input logic [1:0] a, input logic [3:0] d, output logic [3:0] q, r, n);
  logic [3:0] m [4];
  logic [3:0] rom [0:3];
  integer i;
  initial begin
    n = 4'd3;
    for (i = 0; i < 4; i = i + 1) m[i] = 4'd8 + i[3:0];
    m[2] = 4'd1;
    rom[1] = 4'd5;
    rom[3][0] = 1'b1;
  end
  always @(posedge clk) begin
    if (we) m[a] <= d;
    if (we) rom[a][3:1] <= d[3:1];
    n <= n + 1;
    q <= m[a];
    r <= rom[a];
  end
endmodule
