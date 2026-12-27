// @test: dataflow
// @desc: every copy of a module gets the items that name an instance declared later above it
// @lrm: VLX-DATAFLOW, 23.8
// @top: top
module leaf (input logic clk, output logic o, r);
  assign o = w.x;
  always_ff @(posedge clk) r <= w.x;
endmodule

module mid (input logic clk, output logic o, r);
  leaf l (.*);
endmodule

module last (input logic a);
  logic x;
  assign x = ~a;
endmodule

module top (input logic clk, a, output logic y, z, p, q);
  mid m (clk, y, p);
  mid n (clk, z, q);
  last w (a);
endmodule
