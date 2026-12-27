// @test: codegen
// @desc: several inout ports that drive one wired net have no rtlil form, one that drives it alone has
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
// @lrm: VLX-RTLIL, 6.6, 23.3
// @top: top
module ask (inout wor r, input logic a);
  assign r = a;
endmodule

module see (inout wor r, output logic y);
  assign y = r;
endmodule

module top (input logic a, b, output logic y, z);
  wor one, two;
  ask k1 (one, a);
  see s1 (one, y);
  ask k2 (two, a);
  ask k3 (two, b);
  see s2 (two, z);
endmodule
