// @test: codegen
// @desc: $readmemh writes only the words that its file gives, over what is set before
// @lrm: VLX-RTLIL, 21.4
// @top: top
module top (input logic clk, input logic [2:0] ad, output logic [7:0] q, r);
  logic [7:0] m [0:7];
  logic [7:0] two [0:7];
  initial begin
    for (int i = 0; i < 8; i++) m[i] = 8'hee;
    $readmemh("data/rtlil_readmem_partial.hex", m);
    $readmemh("data/rtlil_readmem_partial.hex", two, 0, 3);
    $readmemh("data/rtlil_readmem_range.hex", two, 4, 7);
  end
  always_ff @(posedge clk) begin
    q <= m[ad];
    r <= two[ad];
  end
endmodule
