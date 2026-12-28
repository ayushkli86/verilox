// @test: dataflow
// @desc: variables of named blocks that are read by their path from outside, also in generate loops
// @lrm: VLX-DATAFLOW, 9.3.5, 6.21, 23.6
// @top: top
module child(input logic [3:0] d, output logic [3:0] q); assign q = ~d; endmodule
module top(input logic clk, input logic [3:0] a, input logic s, output logic [3:0] y, z, w, v, output logic [1:0] p);
  for (genvar i = 0; i < 2; i++) begin : g
    logic [3:0] r;
    assign p[i] = blk.inner.n[i];
    always_ff @(posedge clk) begin : blk
      logic [3:0] cnt; if (s) cnt = cnt + a + i;
      begin : inner logic [3:0] n; n = cnt ^ r; r <= n; end
    end
  end
  assign y = g[0].blk.cnt; assign z = g[1].blk.inner.n;
  child u (.d(c.m), .q(w));
  always_comb begin : c logic [3:0] m; m = a + 1; end
  always_latch begin : l logic [3:0] k; if (s) k = a; end
  assign v = l.k;
endmodule
