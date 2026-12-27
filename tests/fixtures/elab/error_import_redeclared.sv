// @test: elab
// @desc: a name imported from two packages, or imported and declared in one scope, and an export of a name that the package does not import
// @expect: error
// @diag: E-REDECLARED
// @diag: E-UNDECLARED
// @lrm: 26.3, 26.6
// @top: top
package pa;
  localparam int A = 1;
  localparam int B = 2;
  typedef logic [3:0] t;
endpackage

package pb;
  localparam int A = 3;
  export pa::B;
endpackage

module top;
  import pa::A;
  import pb::A;
  import pa::A;
  import pa::t;
  typedef logic t;
  if (1) begin : g
    import pb::A;
    localparam int B = pb::B;
  end
endmodule
