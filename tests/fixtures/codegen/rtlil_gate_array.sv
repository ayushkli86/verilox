// @test: codegen
// @desc: each gate of an array takes its bit of a vector and shares a terminal of one bit
// @expect: ok
// @lrm: VLX-RTLIL, 28.3
// @top: top
module top (
    input [3:0] a, b,
    input en,
    output [3:0] y, z, t, n,
    output p, q
);
  and g1[3:0] (y, a, b, en);
  nand g2[3:0] (z, a, en);
  bufif1 g3[3:0] (t, a, b);
  not g4[3:0] (n, a);
  or g5[1:0] ({p, q}, a[1:0], en);
endmodule
