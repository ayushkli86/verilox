// @test: dataflow
// @desc: several bits of a signal that are synchronized side by side, in one register or each on its own, are skewed; independent signals are not
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: ok
module sync #(parameter int W = 1) (input logic clk, input logic [W-1:0] d, output logic [W-1:0] q);
  logic [W-1:0] m;
  always_ff @(posedge clk) begin m <= d; q <= m; end
endmodule
module top (
  input logic ca, cb, input logic [1:0] d, input logic go, stop,
  output logic [3:0] count_b, output logic both, run
);
  logic [3:0] count;
  logic [1:0] pair, pair_b;
  logic go_a, stop_a, go_b, stop_b;
  always_ff @(posedge ca) begin count <= count + 1; pair <= d; go_a <= go; stop_a <= stop; end
  sync #(4) u_count (.clk(cb), .d(count), .q(count_b));
  sync u_low (.clk(cb), .d(pair[0]), .q(pair_b[0]));
  sync u_high (.clk(cb), .d(pair[1]), .q(pair_b[1]));
  sync u_go (.clk(cb), .d(go_a), .q(go_b));
  sync u_stop (.clk(cb), .d(stop_a), .q(stop_b));
  always_ff @(posedge cb) begin both <= &pair_b; run <= go_b & ~stop_b; end
endmodule
