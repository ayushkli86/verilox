// @test: elab
// @desc: a named type with packed dimensions as a type argument
// @lrm: 6.20.3, 6.23, 7.4.1
// @top: top
package p;
  typedef logic signed [3:0] nib_t;
  typedef struct packed {logic [4:0] a; logic b;} s_t;
endpackage
module leaf #(parameter type T = logic, parameter type U = logic [1:0]) ();
  localparam int B = $bits(T), C = $bits(U);
  T t;
endmodule
module top #(parameter type D = p::nib_t [2:0]) ();
  import p::*;
  leaf #(.T(nib_t [1:0])) by_name ();
  leaf #(p::s_t [3:0], D [1:0]) by_position ();
  leaf #(.T(D [1:0][2:0])) nested ();
  localparam int BITS = $bits(nib_t [4:0]), SIZE = $size(D [6:0]), LEFT = $left(p::s_t [0:2]);
  localparam bit SAME = type(nib_t [1:0]) == type(nib_t [1:0]);
  s_t [1:0] v;
  localparam int SELECT = $bits(v[1:1]);
endmodule
