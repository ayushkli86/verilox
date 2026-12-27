// @test: elab
// @desc: a call gives every argument without a default, and no other
// @lrm: 13.5.3, 13.5.4
// @top: top
// @expect: error
// @diag: E-CALL-ARGS
module top (input logic a, output logic w, x, y, z);
  function automatic logic f(input logic p, q, r = 1'b0);
    return p & q & r;
  endfunction
  assign w = f(a, a);
  assign x = f(a);
  assign y = f(a, a, a, a);
  assign z = f(.p(a), .q(a), .s(a));
endmodule
