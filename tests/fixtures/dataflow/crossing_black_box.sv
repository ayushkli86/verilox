// @test: dataflow
// @desc: a black box without inputs that change makes a clock of its own; one whose outputs are not known can drive what is connected to it, and uses the first stage of a synchronizer
// @lrm: VLX-DATAFLOW, VLX-NETLIST, 9.4.2
// @top: top
// @blackbox
module top (input logic ca, d, output logic good, o, p, q);
  logic a, m, n;
  wire cb, cc;
  rc_osc u_osc (.en(1'b1), .Y(cb));
  always_ff @(posedge ca) a <= d;
  always_ff @(posedge cb) begin m <= a; o <= m; end
  always_ff @(posedge cb) begin n <= a; good <= n; end
  rc_osc u_other (.clk_out(cc));
  always_ff @(posedge cc) q <= a;
  pad u_pad (.din(m), .dout(p));
endmodule
