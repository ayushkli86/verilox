// @test: dataflow
// @desc: flip-flops with an enable that is tied high and stages with a reset from two sources synchronize, one whose reset is from the other domain or that loads two others does not
// @lrm: VLX-DATAFLOW, 9.4.2, 23.3.3
// @top: top
// @scan: top.o
module dffe (input logic c, e, d, output logic q);
  always_ff @(posedge c) if (e) q <= d;
endmodule
module top (input logic ca, cb, r1, r2, d, output logic o, q, t, u, v);
  logic a, m, n, k, w, stop;
  dffe u_a (ca, 1'b1, d, a);
  dffe u_1 (cb, 1'b1, a, m);
  dffe u_2 (cb, 1'b1, m, o);
  always_ff @(posedge ca) stop <= r1;
  always_ff @(posedge cb) if (r1 | r2) {q, n} <= '0; else {q, n} <= {n, a};
  always_ff @(posedge cb) if (r1 | stop) k <= '0; else k <= a;
  always_ff @(posedge cb) t <= k;
  always_ff @(posedge cb) begin w <= a; u <= w; v <= w; end
endmodule
