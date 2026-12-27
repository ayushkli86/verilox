// @test: dataflow
// @desc: implication and equivalence have one bit, and their operands keep their own width in a wider assignment
// @lrm: VLX-DATAFLOW, 11.4.7, 11.6.1
// @top: top
module top (input logic [2:0] a, b, output logic [5:0] y, z);
  assign y = (a + b) -> b;
  assign z = ((a + b) <-> b) + 1;
endmodule
