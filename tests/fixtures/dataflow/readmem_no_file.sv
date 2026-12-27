// @test: dataflow
// @desc: a memory file is not read when a constant condition on its name is false
// @lrm: VLX-DATAFLOW, 21.4, 12.4
// @top: top
module top #(parameter FILE = "") (
  input logic clk, we, input logic [3:0] a, input logic [7:0] d, output logic [7:0] q
);
  logic [7:0] mem [16];
  initial begin
    if (FILE != "") $readmemh(FILE, mem);
    if (|FILE) $readmemb(FILE, mem);
    if (FILE) $readmemh(FILE, mem);
  end
  always @(posedge clk) begin
    if (we) mem[a] <= d;
    q <= mem[a];
  end
endmodule
