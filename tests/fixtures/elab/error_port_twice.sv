// @test: elab
// @desc: a port is connected once in an instance
// @lrm: 23.3.2.2
// @top: top
// @expect: error
// @diag: E-PORT-TWICE
module leaf (input logic a, output logic y);
  assign y = a;
endmodule
module top (input logic p, q, output logic y);
  leaf u (.a(p), .a(q), .y(y));
endmodule
