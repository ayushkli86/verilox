// @test: codegen
// @desc: a module that drives some bits of a modport member, by itself or below, has an output for them and an input for the others
// @lrm: VLX-RTLIL, 25.5
// @top: top
interface bus;
  logic [3:0] q;
  logic r;
  modport drives (output q, output r);
endinterface

module low (bus.drives p, output logic parity);
  assign p.q[1:0] = 2'b01;
  assign parity = ^p.q;
endmodule

module middle (bus.drives p, input logic a, output logic parity);
  low u (.p(p), .parity(parity));
  assign p.q[2] = a;
endmodule

module top (input logic a, output logic [3:0] y, output logic r, parity);
  bus b ();
  middle m (.p(b), .a(a), .parity(parity));
  assign b.q[3] = ~a;
  assign b.r = a;
  assign y = b.q;
  assign r = b.r;
endmodule
