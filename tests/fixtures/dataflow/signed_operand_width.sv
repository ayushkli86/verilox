// @test: dataflow
// @desc: the operand of $signed has all its bits, also when a constant condition leaves a shorter branch
// @lrm: VLX-DATAFLOW, 11.4.11, 11.7
// @top: top
module top (input logic [2:0] c, output logic [5:0] y);
  assign y = $signed(1'b1 ? c[0] : c);
endmodule
