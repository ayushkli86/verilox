// @test: codegen
// @desc: every built-in gate of a netlist, with and without a name, several inputs or outputs, a constant and a generate block
// @lrm: VLX-NETLIST, 28.3, 27.4
// @top: top
module top (input [3:0] a, output [7:0] y, output [1:0] g, output [2:0] b);
  wire w;
  and (y[0], a[0], a[1], a[2]);
  nand n1 (y[1], a[0], a[1], a[2]);
  or n2 (y[2], a[0], a[3]), n3 (w, a[1], a[2]);
  nor (y[3], w, a[3], 1'b0);
  xor n4 (y[4], a[0], a[1], a[2], a[3]);
  xnor n5 (y[5], a[0], a[1]);
  buf (y[6], b[0], w);
  not n6 (y[7], b[1], b[2], a[3]);
  genvar i;
  generate
    for (i = 0; i < 2; i = i + 1) begin : s
      nand u (g[i], a[i], a[i + 2]);
    end
  endgenerate
endmodule
