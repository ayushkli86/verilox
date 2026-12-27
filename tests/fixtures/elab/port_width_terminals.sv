// @test: elab
// @desc: a terminal of a gate or a primitive has one bit; an unsized constant that fits is one
// @expect: warning
// @lrm: 28.3, 29
// @diag: W-PORT-WIDTH
// @top: top
primitive pass (o, i);
  output o;
  input i;
  table
    0 : 0;
    1 : 1;
  endtable
endprimitive

module top (input logic [3:0] a, b, output wire [3:0] w, output wire x, y, z);
  and g1 [3:0] (w, a, b[0]);
  or g2 (x, a[0], b[0], 0);
  or g3 (y, a, b[0]);
  pass p (z, b);
endmodule
