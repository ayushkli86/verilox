// @test: elab
// @desc: undeclared names in an expression that is connected to a port or a gate are implicit nets, but not the base of a select
// @expect: error
// @diag: N-IMPLICIT-NET
// @diag: E-UNDECLARED
// @lrm: 6.10, 23.3
// @top: top
module sub (input [1:0] a, output [1:0] y);
  assign y = ~a;
endmodule

module top (input a, output y);
  sub u (.a({a, a}), .y({p, q}));
  sub v (.a(r + 1), .y());
  sub w (.a(a ? {t, a} : 2'(e)), .y());
  and g (y, p ^ q, r);
  sub x (.a(s[1:0]), .y());
endmodule
