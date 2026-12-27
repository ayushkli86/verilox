// @test: elab
// @desc: defparam through the index of a generate loop, two levels down, from inside a block and with the name of the top module
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: 23.10.1, 23.6
// @top: top
module leaf;
  parameter int W = 1;
  logic [W-1:0] q;
endmodule

module pair;
  leaf v ();
endmodule

module top;
  localparam int K = 2;
  for (genvar i = 0; i < 3; i++) begin : g
    leaf u ();
  end
  if (1) begin : b
    leaf u ();
    defparam u.W = 6;
  end
  pair p ();
  leaf w ();
  defparam g[K-1].u.W = 5;
  defparam p.v.W = 4;
  defparam top.w.W = 7;
endmodule
