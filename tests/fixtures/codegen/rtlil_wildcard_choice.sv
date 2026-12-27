// @test: codegen
// @desc: wildcards that a constant condition chooses stay wildcards in rtlil
// @lrm: VLX-RTLIL, 11.4.6, 12.5.1
// @top: top
module top #(parameter bit H = 1) (input logic [3:0] a, output logic y, z, w);
  assign y = a ==? (H ? 4'b1??? : 4'b0???);
  always_comb casez (a) (H ? 4'b1??? : 4'b0???): z = 1; default: z = 0; endcase
  always_comb casez (4'b1??0) a: w = 1; default: w = 0; endcase
endmodule
