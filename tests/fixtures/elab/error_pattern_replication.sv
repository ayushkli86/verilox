// @test: elab
// @desc: a replication in an assignment pattern has as many values as the array has elements, and a constant array has a largest size
// @lrm: 10.9.1
// @top: top
// @expect: error
// @diag: E-PATTERN-COUNT
// @diag: E-ELAB-LIMIT
module top (input logic a, output logic y);
  localparam logic P [1024][1025] = '{default: 0};
  logic v [4], w [4];
  assign v = '{2{a, 1'b0}};
  assign w = '{3{a}};
  assign y = P[3][4] ^ v[0] ^ w[0];
endmodule
