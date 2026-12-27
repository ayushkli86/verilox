// @test: elab
// @desc: a modport that lists names the interface does not have, a port that stands for nothing, a signal behind a port and input ports that are driven
// @lrm: 25.5
// @top: top
// @expect: error
// @diag: E-UNDECLARED
// @diag: E-MODPORT-DIR
interface bus;
  logic [7:0] d;
  modport bad (input missing, .e(nothing[0]));
  modport s (input .low(d[3:0]), .ends({d[7], d[0]}), .open());
endinterface

module sink (bus.s b, output logic [3:0] q, output logic r, t);
  assign q = b.low;
  assign r = b.open;
  assign t = b.d[7];
  assign b.low[0] = 1'b0;
  assign b.ends = 2'b11;
endmodule

module top (output logic [3:0] q, output logic r, t);
  bus b ();
  assign b.d = 8'h5a;
  sink u (.b(b), .q(q), .r(r), .t(t));
endmodule
