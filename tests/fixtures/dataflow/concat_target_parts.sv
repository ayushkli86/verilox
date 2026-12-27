// @test: dataflow
// @desc: each target of an assignment to a concatenation depends only on its part of the value, also in nested concatenations and shift registers
// @lrm: VLX-DATAFLOW, 10.3.2, 11.4.12, 11.4.12.1
// @top: top
// @expect: ok
module top (input logic clk, a, b, c, input logic [3:0] d, output logic x, y, output logic [3:0] p, q, output logic [2:0] r, output logic [1:0] s);
  logic r1, r2, r3;
  assign {x, y} = {a, b};
  assign {p[1:0], q, p[3:2]} = {{d[0], a}, {b, {c, d[2:1]}}, {2{c}}};
  always_ff @(posedge clk) {r3, r2, r1} <= {r2, r1, c};
  assign r = {r3, r2, r1};
  assign {s[0], s[1]} = {2{d[2]}};
endmodule
