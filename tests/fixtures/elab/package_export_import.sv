// @test: elab
// @desc: a package exports the declaration that it sees under a name: that of an import of the name before those of wildcard imports, and none for a name that only a function of it declares
// @lrm: 26.3, 26.6
// @top: top
package pa;
  localparam int A = 1;
  localparam int B = 2;
  localparam int C = 3;
endpackage

package pb;
  localparam int A = 11;
  localparam int B = 12;
  localparam int C = 13;
endpackage

package both;
  import pa::A;
  import pa::*;
  import pb::*;
  export pb::B;
  export *::*;
  function automatic int twice(int C);
    return C * 2;
  endfunction
endpackage

module top;
  import both::*;
  import pa::C;
  localparam int X = A;
  localparam int Y = B;
  localparam int Z = both::twice(C);
endmodule
