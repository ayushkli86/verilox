// @test: elab
// @desc: a parameter in a header can have a type name with dimensions
// @lrm: 6.20.1
// @top: top
module sub #(parameter int N = 2, type T = logic, T [N-1:0] INIT = '1, int M = 1) (
  output logic [N-1:0] y
);
  assign y = INIT[N-1:0] >> M;
endmodule
module top (output logic [3:0] y);
  sub #(.N(4)) u (.y);
endmodule
