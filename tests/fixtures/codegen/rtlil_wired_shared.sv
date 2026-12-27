// @test: codegen
// @desc: a module that drives a wired net of another one reads what all its drivers give
// @lrm: VLX-RTLIL, 6.6, 23.6
// @top: top
interface lines;
  wand [1:0] sda;
endinterface

module node (lines l, input logic [1:0] d, output logic [1:0] q);
  assign l.sda = d;
  assign q = l.sda;
endmodule

module ask (input logic a, b, output logic y);
  assign top.irq = a;
  assign top.irq = b;
  assign y = top.irq;
endmodule

module top (input logic [1:0] a, b, output logic [1:0] x, y, output logic u, v, w);
  wor irq;
  lines l ();
  node n1 (l, a, x);
  node n2 (l, b, y);
  ask k1 (a[0], b[0], u);
  ask k2 (a[1], b[1], v);
  assign w = irq;
endmodule
