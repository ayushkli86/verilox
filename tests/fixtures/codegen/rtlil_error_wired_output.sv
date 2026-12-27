// @test: codegen
// @desc: an output or a net that can be z has no rtlil form on a wired net with other drivers; alone, or itself wired, it has
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
// @lrm: VLX-RTLIL, 6.6, 23.3
// @top: top
module ask (output tri o, output wor p, input logic a, en);
  tri t;
  assign t = en ? a : 1'bz;
  assign o = t;
  assign p = en ? a : 1'bz;
endmodule

module top (input logic a, b, en, output logic v, w, x, y, z);
  wor one, two, three, four, five;
  tri t;
  ask k1 (one, four, a, en);
  ask k2 (two, five, a, en);
  assign two = b, five = b;
  assign t = en ? a : 1'bz;
  assign three = t, three = b;
  assign v = one, w = two, x = three, y = four, z = five;
endmodule
