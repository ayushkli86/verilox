// @test: dataflow
// @desc: variables of blocks in each of several equal instances
// @lrm: VLX-DATAFLOW, 9.3.5, 23.6
// @top: top
module leaf (input logic a, output logic x);
  for (genvar i = 0; i < 2; i++) begin : g
    logic t;
    always_comb begin : b logic v; v = ~a; t = v; end
  end
  assign x = g[0].t;
endmodule
module top (input logic a, output logic p, q, r, z, w);
  leaf u1 (.a, .x(p));
  leaf u2 (.a(~a), .x(q));
  leaf u3 (.a(u2.g[0].b.v), .x(r));
  assign z = u2.g[1].b.v;
  assign w = u1.g[0].b.v;
endmodule
