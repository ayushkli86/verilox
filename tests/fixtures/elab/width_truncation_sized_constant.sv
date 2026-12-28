// @test: elab
// @desc: adding or multiplying a constant with its size needs that many bits, one without a size those of its value
// @lrm: VLX-LINT, 5.7.1, 11.6
// @top: top
// @expect: warning
// @diag: W-WIDTH-TRUNC
module top (input logic [7:0] a, b, output logic [7:0] sum, more, next, mask, same);
  assign sum = a * b + 16'd100;
  assign more = a - (12'd1);
  assign next = a + 1;
  assign mask = a & 16'h00ff;
  assign same = a + 8'd1;
endmodule
