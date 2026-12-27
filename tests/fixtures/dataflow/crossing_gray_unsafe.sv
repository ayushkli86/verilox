// @test: dataflow
// @desc: digits of a Gray code that load at different times, move between bits, skip values, come from two counters or give way to several constants are skewed
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: ok
module sync (input logic clk, input logic [1:0] d, output logic [1:0] q);
  logic [1:0] m;
  always_ff @(posedge clk) begin m <= d; q <= m; end
endmodule
module top (input logic ca, cb, rst, input logic [1:0] en, output logic [1:0] q [7]);
  logic [3:0] bin, other;
  logic [1:0] gray, apart, shifted, rotated, skipping, constants, parities, chosen;
  assign gray = {bin[1], bin[1] ^ bin[0]};
  always_ff @(posedge ca) begin
    bin <= bin + 1;
    other <= other - 1;
    chosen <= en[0] ? gray : other[1:0] ^ {1'b0, other[1]};
    shifted <= rst ? 2'b11 : {shifted[1] ^ shifted[0], shifted[1]};
    rotated <= en[0] ? {rotated[0], rotated[1]} : gray;
    constants <= en[0] ? 2'b01 : en[1] ? 2'b10 : gray;
    parities <= {bin[3] ^ bin[2], bin[1] ^ bin[0]};
    if (en[0]) skipping <= apart;
  end
  for (genvar i = 0; i < 2; i++) always_ff @(posedge ca) if (en[i]) apart[i] <= gray[i];
  sync u_apart (.clk(cb), .d(apart), .q(q[0]));
  sync u_shifted (.clk(cb), .d(shifted), .q(q[1]));
  sync u_rotated (.clk(cb), .d(rotated), .q(q[2]));
  sync u_skipping (.clk(cb), .d(skipping), .q(q[3]));
  sync u_constants (.clk(cb), .d(constants), .q(q[4]));
  sync u_parities (.clk(cb), .d(parities), .q(q[5]));
  sync u_chosen (.clk(cb), .d(chosen), .q(q[6]));
endmodule
