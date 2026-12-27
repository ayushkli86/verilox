// @test: dataflow
// @desc: bits of a register that keep their value show it next to the hold, so that their enable is found
// @lrm: VLX-DATAFLOW, 10.4.2
// @top: top
module top (input logic clk, input logic [1:0] en, input logic [7:0] b, output logic [7:0] q);
  always_ff @(posedge clk) begin
    if (en[0]) q[7:2] <= b[5:0];
    if (en[1]) q[4:3] <= 2'b01;
  end
endmodule
