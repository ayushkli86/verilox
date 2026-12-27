// @test: elab
// @desc: a name that a package only imports does not come with its wildcard import, so another package can offer it
// @lrm: 26.3, 26.6
// @top: top
package first;
  localparam int A = 11;
endpackage

package second;
  import first::A;
  localparam int B = A + 1;
endpackage

package third;
  localparam int A = 33;
endpackage

module top;
  import second::*;
  import third::*;
  localparam int P = A;
  localparam int Q = B;
endmodule
