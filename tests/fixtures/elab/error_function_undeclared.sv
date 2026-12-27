// @test: elab
// @desc: a name in the body of a function that nothing declares
// @lrm: 13.4, 6.10
// @top: top
// @expect: error
// @diag: E-UNDECLARED
module top (input logic [3:0] a, output logic [3:0] y, z);
  function automatic logic [3:0] f(input logic [3:0] v);
    f = v + missing;
  endfunction
  assign y = f(a), z = f(~a);
endmodule
