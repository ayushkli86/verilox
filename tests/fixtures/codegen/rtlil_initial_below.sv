// @test: codegen
// @desc: rtlil gives registers the first values that modules above compute, each instance its own
// @lrm: VLX-RTLIL, 9.2.1, 23.6
// @top: top
module leaf (input logic clk, input logic [3:0] a, output logic [3:0] q);
  logic [3:0] r = 1, k;
  always @(posedge clk) r <= r + a;
  assign q = r ^ k;
endmodule
module mid (input logic clk, input logic [3:0] a, output logic [3:0] q, p);
  leaf x (.clk, .a, .q);
  leaf y (.clk, .a(~a), .q(p));
  initial begin x.r = 4'd2 + 4'd5; x.k = 4'd9; y.k = 0; end
endmodule
module top (input logic clk, input logic [3:0] a, output logic [3:0] y0, y1, y2, y3, y4, y5, y6);
  leaf u (.clk, .a, .q(y0));
  leaf v (.clk, .a, .q(y1));
  mid m (.clk, .a, .q(y2), .p(y3));
  mid n (.clk, .a(a + 1), .q(y4), .p(y5));
  logic [3:0] t, w;
  always @(posedge clk) w <= w + t;
  initial begin t = 5; w = t + 1; u.r = t; u.k = 0; end
  initial v.k = 3;
  initial m.y.r = 4'hc;
  assign y6 = w ^ u.r;
endmodule
