// @test: dataflow
// @desc: a variable of a named block that another module reads, below it or above it
// @lrm: VLX-DATAFLOW, 9.3.5, 23.6
// @top: top
module leaf (input logic [1:0] a, output logic [1:0] v);
  always_comb begin : b
    logic [1:0] t;
    t = ~a;
    begin : c logic [1:0] n; n = t ^ 2'd1; end
  end
  assign v = top.d.m;
endmodule
module top (input logic [1:0] a, output logic [1:0] x, y, z, v, w);
  leaf u [1:0] (.a(a), .v({w, v}));
  assign x = u[0].b.t;
  assign y = u[1].b.c.n;
  always_comb begin : d logic [1:0] m; m = a + 1; end
  assign z = d.m;
endmodule
