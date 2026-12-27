// @test: dataflow
// @desc: an assignment pattern as a target gives each variable its element
// @lrm: VLX-DATAFLOW, 10.9
// @expect: warning
// @diag: W-UNFOLLOWED
// @top: top
module top (input logic clk, input logic [3:0] a, b, output logic [3:0] y, z, w, x, q0, q1,
            output logic [7:0] u, v);
  typedef struct packed {logic [3:0] f, g;} st;
  typedef logic [3:0] pair_t [2];
  st s;
  pair_t p;
  assign s = {b, a};
  assign p = '{a, b};
  assign '{y, z} = s;
  always_comb pair_t'{w, x} = '{b, 1};
  always_ff @(posedge clk) '{q0, q1} <= st'{q1, a};
  assign '{u, v} = p;
endmodule
