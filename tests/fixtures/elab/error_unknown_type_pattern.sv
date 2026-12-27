// @test: elab
// @desc: assignment patterns whose type does not fit or is not a type
// @lrm: 10.9
// @expect: error
// @diag: E-PATTERN-COUNT
// @diag: E-UNKNOWN-TYPE
// @diag: E-UNDECLARED
// @top: top
module top (input logic a, output logic [1:0] w, x, y, z);
  typedef logic [1:0] pair_t;
  localparam int N = 2;
  assign w = pair_t'{a, a, a};
  assign x = N'{a, a};
  assign y = missing_t'{a, a};
  assign z = pair_t'{a, a};
endmodule
