// @test: codegen
// @desc: rtlil makes one reset of the edges that a condition such as !a || !b tests, also in front of another reset
// @lrm: VLX-RTLIL, 9.4.2
// @top: top
module top (
    input logic clk, a_n, b_n, clear,
    input logic [1:0] d,
    output logic [1:0] either, nand_form, both
);
  always_ff @(posedge clk or negedge a_n or negedge b_n)
    if (!a_n || !b_n) either <= 2'b01;
    else either <= d;

  always_ff @(posedge clk or negedge a_n or posedge clear)
    if (~(a_n & clear == 0)) nand_form <= 2'b10;
    else if (d[0]) nand_form <= ~d;

  always_ff @(posedge clk or negedge a_n or negedge b_n or posedge clear)
    if (!(a_n && b_n)) both <= 2'b01;
    else if (clear) both <= 2'b10;
    else both <= d;
endmodule
