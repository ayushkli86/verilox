// @test: dataflow
// @desc: a memory written at a run-time index has a second driver when another block writes bits that the index can reach, or when one of two such blocks is an always_ff; other elements, other bits of a word and the two ports of always blocks are not reported
// @lrm: VLX-DATAFLOW, 9.2, 11.5.3
// @top: top
// @expect: warning
// @diag: W-MULTI-DRIVER
module top (
  input  logic clk, ck2, input logic [1:0] w, r, input logic [2:0] far, input logic [7:0] d,
  output logic [7:0] y
);
  logic [7:0] fixed [0:3], twice [4], ports [4], lanes [4], split [4], rows [2][4], own [8];
  always_ff @(posedge clk) fixed[w] <= d;
  always_ff @(posedge clk) fixed[3] <= 8'd1;
  always_ff @(posedge clk) twice[w] <= d;
  always_ff @(posedge ck2) twice[r] <= d;
  always @(posedge clk) ports[w] <= d;
  always @(posedge ck2) ports[r] <= d;
  always_ff @(posedge clk) split[{1'b0, w[0]}] <= d;
  always_ff @(posedge clk) split[3] <= d;
  always_ff @(posedge clk) own[(far <= 3'd3) ? far : 3'd6] <= d;
  always_ff @(posedge clk) own[6] <= d;
  for (genvar i = 0; i < 2; i++) begin : g
    always_ff @(posedge clk) lanes[w][4*i+:4] <= d[4*i+:4];
    always_ff @(posedge clk) rows[i][far] <= d;
  end
  assign y = fixed[r] ^ twice[r] ^ ports[r] ^ lanes[r] ^ split[r] ^ rows[w[0]][r] ^ own[far];
endmodule
