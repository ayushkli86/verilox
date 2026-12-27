// @test: codegen
// @desc: rtlil has a wire and a register for a static variable of a block that keeps its value
// @lrm: VLX-RTLIL, 6.21, 9.3.4
// @top: top
module top (input logic clk, rst, input logic [3:0] d, output logic [3:0] total, late);
  always_ff @(posedge clk) begin : counter
    static logic [3:0] sum;
    if (rst) sum = 0;
    else sum = sum + d;
    total <= ~sum;
  end
  always_ff @(posedge clk) begin
    static logic [3:0] stage;
    stage <= d;
    late <= stage;
  end
endmodule
