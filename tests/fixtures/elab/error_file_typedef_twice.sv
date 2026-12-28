// @test: elab
// @desc: a type or parameter declared twice at file level is an error, one in a package or module of the same name is not
// @lrm: 6.18, 6.20
// @top: top
// @expect: error
// @diag: E-REDECLARED
typedef logic [3:0] word_t;
typedef logic [7:0] word_t;
parameter int N = 1;
parameter int N = 2;
package p; typedef logic [1:0] word_t; endpackage
module top (output word_t y);
  typedef logic word_t;
  word_t one;
  assign one = 1'b1;
  assign y = '1;
endmodule
