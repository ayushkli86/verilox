// @test: codegen
// @desc: elaborated output reports a port of several directions that is connected to a variable
// @lrm: VLX-EMIT, 23.2.2.1, 23.3.3.2
// @top: top
// @expect: error
// @diag: E-EMIT-UNSUPPORTED
module leaf (.p({a, b}));
  input a;
  output b;
  assign b = ~a;
endmodule
module top (input logic a, output logic y);
  leaf u (.p({a, y}));
endmodule
