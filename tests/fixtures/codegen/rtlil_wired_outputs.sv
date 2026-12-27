// @test: codegen
// @desc: outputs of instances take part in the or and the and of wired nets, also those in an interface
// @lrm: VLX-RTLIL, 6.6, 23.3, 25.5
// @top: top
interface req_if;
  wor req;
  modport drive (output req);
endinterface

module inv (input logic a, output logic [1:0] o);
  assign o = {a, ~a};
endmodule

module ask (req_if.drive r, input logic a);
  assign r.req = a;
endmodule

module top (input logic a, b, c, output logic [1:0] y, z, output logic v, s);
  wor [1:0] w;
  wand [1:0] n;
  inv i1 (a, w);
  inv i2 (b, w);
  inv i3 (c, n);
  assign n = {a, b};
  assign y = w, z = n;
  req_if r ();
  ask k1 (r, a);
  ask k2 (r, b);
  assign v = r.req;
  assign s = i1.o[0];
endmodule
