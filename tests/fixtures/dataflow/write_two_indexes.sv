// @test: dataflow
// @desc: a write through two run-time indexes changes each element where both have its values; for a memory the inner one selects the bits
// @lrm: VLX-DATAFLOW, 7.4.6, 11.5.1
// @top: top
module top (input logic clk, we, input logic [1:0] addr, lane, input logic row, input logic [1:0] col,
            input logic [3:0] d, output logic [1:0][2:0][3:0] grid, output logic [7:0] q);
  logic [7:0] mem [4];
  always_comb begin
    grid = '1;
    grid[row][col] = d;
  end
  always_ff @(posedge clk) begin
    if (we) mem[addr][lane[0]*4 +: 4] <= d;
    q <= mem[addr];
  end
endmodule
