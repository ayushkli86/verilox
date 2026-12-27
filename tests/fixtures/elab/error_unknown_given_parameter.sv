// @test: elab
// @desc: values given from outside for a parameter that no module has, for one of an instance that does not exist and for a localparam
// @expect: error
// @diag: E-PARAM-UNKNOWN
// @diag: E-PARAM-LOCAL
// @lrm: VLX-CLI, 23.10, 6.20.4
// @top: top
// @parameter: W=8
// @parameter: DEPTH=16
// @parameter: core.W=3
// @parameter: L=1
module top #(parameter int W = 4) (output logic [W-1:0] y);
  localparam int L = 2 * W;
  assign y = '0;
endmodule
