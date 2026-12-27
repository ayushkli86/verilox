// @test: dataflow
// @desc: a clock from a multiplexer, from gates that choose, from an index or from a test multiplexer stands for all the clocks it is chosen from, not for the select
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
module top (input logic ca, cb, cc, tck, tm, sel, s1, s2, d, input logic [1:0] c, input logic i,
            output logic by_mux, by_gates, by_nand, one_hot, enabled, by_index, ta, tb);
  logic a, half, x, b_on;
  wire muxed = sel ? ca : half;
  wire gates = (sel & ca) | (~sel & cb);
  wire nand_a = ~(sel & ca), nand_b = ~(~sel & cb);
  wire nands = ~(nand_a & nand_b);
  wire either = (ca & s1) | (cb & s2);
  wire with_enable = (ca & b_on) | (cb & s2);
  wire test_a = tm ? tck : cc, test_b = tm ? tck : cb;
  always_ff @(posedge ca) a <= d;
  always_ff @(posedge cb) begin half <= ~half; b_on <= s1; end
  always_ff @(posedge muxed) by_mux <= a;
  always_ff @(posedge gates) by_gates <= a;
  always_ff @(posedge nands) by_nand <= a;
  always_ff @(posedge either) one_hot <= a;
  always_ff @(posedge with_enable) enabled <= a;
  always_ff @(posedge c[0]) x <= d;
  always_ff @(posedge c[i]) by_index <= x;
  always_ff @(posedge test_a) ta <= d;
  always_ff @(posedge test_b) tb <= ta;
endmodule
