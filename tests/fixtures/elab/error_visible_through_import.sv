// @test: elab
// @desc: a name or type that a package imports and does not export, or does not use when it exports all it imports, and a package that does not exist
// @expect: error
// @diag: E-UNDECLARED
// @diag: E-UNKNOWN-TYPE
// @lrm: 26.3, 26.6
// @top: top
package base;
  localparam int X = 3;
  localparam int Z = 4;
  typedef logic [3:0] word_t;
endpackage

package plain;
  import base::X;
  import base::word_t;
  localparam int Y = X;
endpackage

package all;
  import base::*;
  export *::*;
  localparam int V = Z;
endpackage

module top (output int a, b, c, d, output logic [3:0] e);
  localparam int L = all::X;
  localparam int M = absent::X;
  plain::word_t w;
  assign a = plain::X;
  assign b = all::X;
  assign c = all::Z;
  assign d = absent::X;
  assign w = '0, e = w;
endmodule
