// @test: codegen
// @desc: elaborated output reports elements of a signed type that a module only gets as a parameter
// @lrm: VLX-EMIT, 7.4.1, 6.20.3
// @expect: error
// @diag: E-EMIT-UNSUPPORTED
// @top: top
module leaf #(parameter type T = logic [7:0]) (input logic [7:0] i, output logic [15:0] y);
  T x;
  assign x = i;
  assign y = x[1];
endmodule
module top (input logic [7:0] i, output logic [15:0] y, z);
  typedef logic signed [3:0] nib_t;
  typedef nib_t [1:0] pair_t;
  struct packed signed {logic [1:0] a, b;} [1:0] s;
  assign s = i;
  assign z = s[1];
  leaf #(.T(pair_t)) u (.i(i), .y(y));
endmodule
