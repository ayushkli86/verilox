// @test: codegen
// @desc: rtlil widens a comparison with wildcards or inside with a signal on its right in a branch of a ?:
// @lrm: VLX-RTLIL, 11.4.6, 11.4.11, 11.4.13, 11.6
// @top: top
module top (input logic s, input logic [3:0] a, b, output logic [5:0] w, x, y, z);
  assign w = 1'b0 ? a ==? b : 'h1f;
  assign x = s ? a !=? b : 6'h2a;
  assign y = s ? a : a inside {b, 4'd3};
  assign z = s ? a ==? 4'b1?0? : a + b;
endmodule
