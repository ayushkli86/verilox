// @test: elab
// @desc: names that packages export one by one, from one package and from all, seen through two packages, by import and by scope
// @lrm: 26.3, 26.6
// @top: top
package base;
  parameter int X = 3;
  parameter int Z = 4;
  typedef logic [X:0] word_t;
  function automatic int next(input int n);
    return n + X;
  endfunction
endpackage

package named;
  import base::*;
  export base::X, base::next;
  parameter int Y = X + 1;
endpackage

package all;
  import base::*;
  export *::*;
  parameter int V = Z;
  typedef word_t pair_t [2];
endpackage

package chain;
  import all::*;
  export all::*;
  localparam int U = Z + V;
endpackage

module top;
  import named::*;
  localparam int P = X + Y;
  localparam int Q = next(1) + named::next(2);
  localparam int R = all::Z + chain::Z + chain::V;
  all::word_t w;
endmodule
