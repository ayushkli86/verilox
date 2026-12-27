// @test: elab
// @desc: defparam of a parameter that does not exist, of a localparam and of an instance that does not exist, and one that leads out of a generate block; one of an array element counts
// @expect: error
// @diag: W-DEFPARAM
// @diag: E-PARAM-UNKNOWN
// @diag: E-PARAM-LOCAL
// @lrm: 23.10.1, 6.20.4
// @top: top
module leaf;
  parameter int W = 1;
  localparam int L = 1;
endmodule

module top;
  leaf u [1:0] ();
  leaf v ();
  defparam v.NONE = 3;
  defparam v.L = 3;
  defparam u[1].W = 3;
  defparam u[2].W = 3;
  defparam absent.W = 3;
  defparam v.W = 2;
  localparam int K = 1;
  defparam K = 3;
  defparam top.NONE = 3;
  if (1) begin : g
    defparam v.W = 5;
  end
endmodule
