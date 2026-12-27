// @test: dataflow
// @desc: an initial block is a second driver of what always_comb or always_latch assigns; an initial value in the declaration and the initial value of a register are not
// @lrm: VLX-DATAFLOW, 9.2, 6.8
// @top: top
// @expect: warning
// @diag: W-MULTI-DRIVER
module top (input logic clk, en, a, output logic x, y, z, q, output logic [1:0] parts);
  logic declared = 1'b0;
  initial begin
    x = 1'b0;
    y = 1'b0;
    q = 1'b0;
    parts[0] = 1'b0;
  end
  always_comb x = a;
  always_latch if (en) y = a;
  always_comb declared = a;
  assign z = declared;
  always_ff @(posedge clk) q <= a;
  always_comb parts[1] = a;
endmodule
