// @test: dataflow
// @desc: a select at a run-time index names the row, the member and the direction that it selects with, and memory ports the element
// @lrm: VLX-DATAFLOW, 7.4.6, 11.5.1
// @top: top
module top (
  input logic clk, input logic [1:0] i, input logic [7:0] n [2][4], d, input logic [15:0] v,
  output logic [7:0] a, b, c, e, f, g
);
  typedef struct packed {logic [3:0][7:0] lo; logic [5:2][7:0] hi;} pair_t;
  pair_t s;
  logic [7:0] m [2][4], t [4][2];
  assign s = {n[0][0], n[1][1], {6{d}}};
  assign a = n[0][i], b = n[1][i];
  assign c = s.lo[i], e = s.hi[i];
  assign f = v[i +: 8], g = v[i -: 8];
  always_ff @(posedge clk) m[1][i] <= d;
  always_ff @(posedge clk) t[i][1] <= m[1][~i];
endmodule
