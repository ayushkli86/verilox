// @test: dataflow
// @desc: a run-time index reads only the bits that its width can reach
// @lrm: VLX-DATAFLOW, 11.5.1
// @top: top
module top (input logic [3:0] a, input logic [1:0] i, output logic y);
  wire [7:0] w;
  assign w[3:0] = a;
  assign y = w[i];
endmodule
