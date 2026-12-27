// @test: codegen
// @desc: rtlil has a module for each type that a type parameter gets, also when their names are alike
// @lrm: VLX-RTLIL, 6.20.3, 7.4.1, 7.2.2
// @top: top
module leaf #(parameter type T = logic) (input logic [7:0] i, output logic [7:0] y);
  T x;
  assign x = i;
  assign y = x[1];
endmodule
module start #(parameter type T = logic) (output logic [7:0] y);
  T x;
  assign y = x.a;
endmodule
module sub #(parameter int W = 1) (output logic [7:0] y);
  typedef struct {logic [7:0] a = W;} t;
  start #(.T(t)) u (y);
endmodule
module top (input logic [7:0] i, output logic [7:0] w, x, y, z);
  typedef logic signed [3:0] nib_t;
  leaf #(.T(logic signed [1:0][3:0])) whole (i, w);
  leaf #(.T(nib_t [1:0])) elements (i, x);
  sub #(1) one (y);
  sub #(2) two (z);
endmodule
