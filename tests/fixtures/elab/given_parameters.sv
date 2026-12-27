// @test: elab
// @desc: values given from outside for parameters of the top module, by name, and for instances below it by path
// @lrm: VLX-CLI, 23.10
// @top: top
// @parameter: W=p::WIDE + 4'd1
// @parameter: NAME="fast"
// @parameter: top.g[1].u.D=5
// @parameter: top.v[0].D=6
package p;
  localparam int WIDE = 11;
endpackage

module leaf #(parameter int D = 1);
  logic [D-1:0] q;
endmodule

module top #(
    parameter int W = 4, parameter NAME = "slow", parameter int L = 2 * W
) (output logic [W-1:0] y);
  for (genvar i = 0; i < 2; i++) begin : g
    leaf u ();
  end
  leaf v [1:0] ();
  assign y = '0;
endmodule
