// @test: dataflow
// @desc: a latch that opens on the clock it gates holds an enable, also when two gates share it; a register of another domain that gates or selects a clock crosses to what the clock loads
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
module icg (input logic clk, en, te, output logic q);
  logic open;
  always_latch if (!clk) open = en | te;
  assign q = clk & open;
endmodule
module top (input logic ca, cb, cc, e1, e2, te, d, output logic a, b, c, s, own, output logic [1:0] mem [2]);
  logic ga, gb, foreign, pick, mine;
  icg u_a (.clk(ca), .en(e1), .te, .q(ga));
  icg u_b (.clk(cb), .en(e2), .te, .q(gb));
  always_ff @(posedge ga) a <= d;
  always_ff @(posedge gb) b <= a;
  always_ff @(posedge cc) {foreign, pick} <= {d, a};
  wire gc = cb & foreign;
  always_ff @(posedge gc) begin c <= d; mem[e1] <= {d, e2}; end
  wire chosen = pick ? ca : cb;
  always_ff @(posedge chosen) s <= d;
  always_ff @(negedge ca) mine <= e2;
  wire gated = ca & mine;
  always_ff @(posedge gated) own <= d;
endmodule
