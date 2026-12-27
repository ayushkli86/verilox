// @test: dataflow
// @desc: unique and priority if without a last else infer no latch, unique0 does, and registers keep their value
// @expect: warning
// @diag: W-LATCH-INFERRED
// @lrm: VLX-DATAFLOW, 12.4.2
// @top: top
module top (input logic clk, input logic [1:0] s, input logic d,
            output logic one, first, most, plain, inner, q);
  always_comb unique if (s == 0) one = 1'b0; else if (s == 1) one = d;
  always_comb priority if (s[0]) first = d; else if (s[1]) first = ~d;
  always_comb unique0 if (s == 0) most = 1'b0; else if (s == 1) most = d;
  always_comb if (s == 0) plain = 1'b0; else if (s == 1) plain = d;
  always_comb unique if (s == 0) inner = 1'b0; else begin if (s == 1) inner = d; end
  always_ff @(posedge clk) unique if (s == 0) q <= 1'b0; else if (s == 1) q <= d;
endmodule
