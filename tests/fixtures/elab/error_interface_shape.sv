// @test: elab
// @desc: arrays of interfaces on ports of another shape, and interfaces, elements and modports that do not exist
// @lrm: 25.3, 25.5, 23.3.3
// @top: top
// @expect: error
// @diag: E-INTERFACE-PORT
// @diag: E-UNDECLARED
interface bus;
  logic d;
  modport s (input d);
endinterface

module one (bus.s b); endmodule
module two (bus b [2]); endmodule
module bad (bus.t b); endmodule

module top;
  bus x ();
  bus xs [3] ();
  one u0 (.b(xs));
  two u1 (.b(x));
  two u2 (.b(xs));
  two u3 [2] (.b(xs));
  one u4 (.*);
  one u5 (.b(xs[3]));
  one u6 (.b(x.t));
  bad u7 (.b(x));
endmodule
