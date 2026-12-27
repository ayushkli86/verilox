// @test: codegen
// @desc: rtlil reports registers with two clocks, both edges of a clock, or an edge that no condition tests
// @lrm: VLX-RTLIL, 9.4.2
// @top: top
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
module top (input logic clk, scan_clk, a_n, b_n, d, output logic two, both, either, edges);
  always @(posedge clk or posedge scan_clk) two <= d;
  always @(edge clk) both <= d;
  always @(posedge clk or negedge clk) either <= d;
  always @(posedge clk or negedge a_n or negedge b_n)
    if (!a_n) edges <= 1'b0;
    else edges <= d;
endmodule
