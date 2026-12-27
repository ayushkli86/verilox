// @test: elab
// @desc: a constant, a function and a type that two wildcard imports offer; the scoped names and a name that both take from one package are fine
// @expect: error
// @diag: E-AMBIGUOUS-IMPORT
// @lrm: 26.3
// @top: top
package base;
  localparam int B = 5;
endpackage

package one;
  import base::B;
  export base::B;
  localparam int S = 1;
  typedef logic [3:0] nib_t;
  function automatic int inc(input int n);
    return n + 1;
  endfunction
endpackage

package two;
  import base::B;
  export base::B;
  localparam int S = 2;
  typedef logic [3:0] nib_t;
  function automatic int inc(input int n);
    return n + 1;
  endfunction
endpackage

module leaf (input int i);
endmodule

module top (input int i, output int y, z, output logic [4:0] b);
  import one::*;
  import two::*;
  logic [S:0] w;
  localparam int L = B;
  nib_t n;
  leaf u (.i(S));
  assign y = inc(i);
  assign z = two::S + one::inc(i);
  assign b = '0, w = '0, n = '0;
endmodule
