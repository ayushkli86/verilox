// @test: elab
// @desc: a let, a result type, an argument type and a default argument that use themselves are errors; a let given to itself is fine
// @lrm: 11.12, 13.4, 13.5
// @top: top
// @expect: error
// @diag: E-RECURSIVE-DEF
// @diag: E-UNDECLARED
module top (input logic a, output logic [6:0] y);
  let own = own;
  let twice(x) = other(x) ^ other(x);
  let other(x) = twice(x) ^ twice(x);
  let flip(x) = ~x;
  function logic [size(1):0] size(int x);
    return x;
  endfunction
  function logic wide(logic [wide(0) + wide(1):0] x);
    return x[0];
  endfunction
  function logic again(logic x = again() ^ again());
    return x ^ a;
  endfunction
  assign y[0] = own;
  assign y[1] = twice(a);
  assign y[2] = flip(flip(flip(a)));
  assign y[4:3] = size(1);
  assign y[5] = wide(1);
  always_comb y[6] = again();
endmodule
