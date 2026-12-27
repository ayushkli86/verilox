// @test: codegen
// @desc: elaborated output reports an instance array of which a defparam changes one element
// @expect: error
// @diag: W-DEFPARAM
// @diag: E-EMIT-UNSUPPORTED
// @lrm: VLX-EMIT, 23.10.1, 23.3.3.5
// @top: top
module leaf #(parameter logic [7:0] V = 1) (output logic [7:0] y);
  assign y = V;
endmodule

module top (output logic [15:0] same, differ);
  leaf #(.V(3)) u [1:0] (.y(same));
  leaf v [1:0] (.y(differ));
  defparam v[1].V = 9;
endmodule
