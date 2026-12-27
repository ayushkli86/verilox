// @test: codegen
// @desc: elaborated output keeps the defaults of structure members
// @lrm: VLX-EMIT, 7.2.2
// @top: top
module leaf #(parameter type T = logic) (input logic clk, input logic [3:0] d, output logic [3:0] y);
  T x;
  always_ff @(posedge clk) x.a <= d;
  assign y = x.a;
endmodule
module top (input logic clk, input logic [3:0] d, output logic [3:0] y, z);
  localparam int N = 3;
  typedef struct {logic [3:0] a = N + 1; logic b [2] = '{0, 1};} s_t;
  s_t v;
  always_ff @(posedge clk) v.a <= d;
  assign z = v.a;
  leaf #(.T(s_t)) u (.clk, .d, .y);
endmodule
