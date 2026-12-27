// @test: dataflow
// @desc: the initializer of a variable that nothing else drives is reported when it reads a signal, as it runs only once; nets, constants and variables that are not read are not
// @lrm: VLX-DATAFLOW, 6.8
// @top: top
// @expect: warning
// @diag: W-INIT-ONCE
module top (input logic clk, a, b, output logic x, y, z);
  parameter int N = 3;
  logic t = a & b;
  wire u = a & b;
  logic unused = a;
  int n = N, m = n + 1;
  logic r = a;
  assign x = t;
  assign y = u;
  always_ff @(posedge clk) r <= m > 2;
  assign z = r;
endmodule
