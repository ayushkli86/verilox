// @test: parse
// @desc: recovery in assignment patterns with a type in front
// @lrm: 10.9
// @expect: error
// @diag: E-EXPECTED-TOKEN
module top (input logic a, output logic y, z);
  assign y = st'{f: 1, g: };
  assign z = p::st'{a, a;
  assign y = f(a)'{a};
  assign z = a;
endmodule
