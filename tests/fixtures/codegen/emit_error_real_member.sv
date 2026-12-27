// @test: codegen
// @desc: elaborated output reports a constant structure with a real member, whose value it does not have
// @lrm: VLX-EMIT, 7.2
// @top: top
// @expect: error
// @diag: E-EMIT-UNSUPPORTED
module top (output logic [15:0] y);
  typedef struct {int a; real r;} mixed_t;
  localparam mixed_t M = '{a: 5, r: 1.5};
  assign y = 16'(int'(M.r * 4)) + 16'(M.a);
endmodule
