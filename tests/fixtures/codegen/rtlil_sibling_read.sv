// @test: codegen
// @desc: signals of instances written before their reader and outputs that are connected already keep one connection
// @lrm: VLX-RTLIL, 23.6
// @top: top
module src (input logic a, output logic o);
  logic x;
  assign x = ~a;
  assign o = x;
endmodule

module inv (input logic a, output logic y);
  assign y = ~a;
endmodule

module up (output logic y);
  assign y = top.s.x;
endmodule

module outer (input logic a, output logic y, z);
  src i (.a, .o(y));
  src j [1:0] (.a, .o());
  assign z = j[1].x;
endmodule

module top (input logic a, output logic y, z, v, w, inout wire io, output logic r);
  wire [1:0] n;
  src s (a, n[0]);
  src t (.a(n[0]), .o(n[1]));
  inv i (s.x, y);
  up u (z);
  outer o (.a, .y(v), .z());
  assign w = t.o ^ o.i.o;
  pad p (io, a);
  assign r = p.p;
endmodule

module pad (inout wire p, input logic d);
  assign p = d;
endmodule
