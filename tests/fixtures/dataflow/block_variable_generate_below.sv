// @test: dataflow
// @desc: variables of named blocks in generate blocks of other modules, below and above
// @lrm: VLX-DATAFLOW, 9.3.5, 27.6, 23.6
// @top: top
module leaf #(parameter N = 2, parameter K = 1) (input logic clk, input logic [3:0] a, output logic [3:0] q);
  for (genvar i = 0; i < N; i++) begin : g
    if (i == K) begin : h
      always_comb begin : b logic [3:0] t; t = a ^ i; begin : c logic [3:0] n; n = t + 1; end end
    end
    always_ff @(posedge clk) begin : r logic [3:0] cnt; cnt = cnt + a + i; end
  end
  assign q = top.w.p.d.m;
endmodule
module mid (input logic clk, input logic [3:0] a, output logic [3:0] q);
  if (1) begin : p
    leaf #(3, 2) l (.*);
    always_comb begin : d logic [3:0] m; m = ~a; end
  end
endmodule
module top (input logic clk, input logic [3:0] a, output logic [3:0] y0, y1, y2, y3, y4, y5);
  logic [3:0] q0, q1;
  leaf u (.clk, .a, .q(q0));
  mid w (.clk, .a, .q(q1));
  assign y0 = u.g[1].h.b.t;
  assign y1 = w.p.l.g[2].h.b.c.n;
  assign y2 = u.g[0].r.cnt;
  assign y3 = w.p.d.m;
  assign y4 = q0 ^ q1;
  for (genvar j = 0; j < 2; j++) begin : s assign y5[2*j+:2] = w.p.l.g[j].r.cnt[2*j+:2]; end
endmodule
