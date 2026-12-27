// @test: dataflow
// @desc: an arithmetic shift by more than any width still depends on the sign bit
// @lrm: VLX-DATAFLOW, 11.4.10
// @top: top
module top (input logic signed [6:0] a, output logic signed [6:0] y, output logic [6:0] z);
  assign y = a >>> 32'hffffffff;
  assign z = a >> 32'hffffffff;
endmodule
