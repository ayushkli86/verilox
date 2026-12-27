// @test: dataflow
// @desc: a name that starts with an instance is that of the closest scope which declares one, also when it comes after the module that reads it and one with that name further out comes before
// @lrm: VLX-DATAFLOW, 23.8, 23.6
// @top: top
module peer #(parameter int C = 1) (input logic [3:0] a);
  logic [3:0] v;
  assign v = a - C;
endmodule

module leaf (input logic [3:0] a, output logic [3:0] y);
  assign y = a ^ beside.v;
endmodule

module mid (input logic [3:0] a, output logic [3:0] x, y);
  leaf u (.a(a), .y(x));
  leaf v (.a(beside.v), .y(y));
  peer #(2) beside (.a(a));
endmodule

module top (input logic [3:0] a, output logic [3:0] x, y);
  peer #(3) beside (.a(a));
  mid m (.a(a), .y(y), .x(x));
endmodule
