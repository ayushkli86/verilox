// @test: elab
// @desc: two modules that instantiate each other more than once without an end are reported once
// @lrm: 23.3.2
// @top: top
// @expect: error
// @diag: E-RECURSIVE-INST
module left #(parameter int N = 0) ();
  right #(N + 1) u ();
  right #(N + 2) v ();
endmodule

module right #(parameter int N = 0) ();
  left #(N + 1) u ();
endmodule

module top;
  left t ();
endmodule
