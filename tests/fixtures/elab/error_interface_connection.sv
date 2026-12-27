// @test: elab
// @desc: interface ports left open or connected to a signal, to another interface or through another modport; u0 is fine
// @lrm: 25.3, 25.5, 23.3.3
// @top: top
// @expect: error
// @diag: E-INTERFACE-PORT
interface bus;
  logic d;
  modport m (output d);
  modport s (input d);
endinterface

interface other;
  logic d;
endinterface

module sink (bus.s b, output logic q);
  assign q = b.d;
endmodule

module top (input logic n, output logic [4:0] q);
  bus x ();
  other o ();
  assign x.d = n, o.d = n;
  sink u0 (.b(x.s), .q(q[0]));
  sink u1 (.q(q[1]));
  sink u2 (.b(n), .q(q[2]));
  sink u3 (.b(o), .q(q[3]));
  sink u4 (.b(x.m), .q(q[4]));
endmodule
