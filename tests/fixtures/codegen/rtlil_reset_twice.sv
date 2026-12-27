// @test: codegen
// @desc: rtlil writes several ifs that test the same reset as one, as Yosys finds a reset only in the first
// @lrm: VLX-RTLIL, 9.4.2, 12.4
// @top: top
module top (
    input logic clk, rst_n, clear_n, en,
    input logic [1:0] d,
    output logic [1:0] a, b, c, e
);
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) a <= 2'b01;
    else a <= d;
    if (rst_n == 1'b0) b <= 2'b10;
    else if (en) b <= a;
  end
  always_ff @(posedge clk or negedge rst_n or negedge clear_n) begin
    if (!rst_n || !clear_n) c <= 2'b00;
    else c <= ~d;
    if (!clear_n || !rst_n) e <= 2'b11;
    else e <= c;
  end
endmodule
