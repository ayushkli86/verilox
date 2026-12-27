// @test: dataflow
// @desc: a read after a blocking write to a memory in the same block gives the new data where the addresses are equal, and is no race
// @lrm: VLX-DATAFLOW, 10.4.1, 7.4
// @top: top
module top (input logic clk, we, input logic [1:0] be, input logic [9:0] wa, ra, input logic [15:0] d,
            input logic [1:0] at, output logic [15:0] q, bytes, output logic [3:0] flags, seen);
  logic [15:0] ram [1024], lanes [1024];
  always @(posedge clk) begin
    if (we) ram[wa] = d;
    q = ram[ra];
  end
  always @(posedge clk) begin
    for (int i = 0; i < 2; i++) if (be[i]) lanes[wa][8*i +: 8] = d[8*i +: 8];
    bytes <= lanes[ra];
  end
  always @(posedge clk) begin
    if (we) flags[at] = d[0];
    seen <= flags;
  end
endmodule
