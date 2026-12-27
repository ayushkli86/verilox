// @test: dataflow
// @desc: bounds and indices at the ends of 64-bit numbers select nothing, or an unknown element that keeps what it depends on
// @lrm: 7.4.6, 10.9.1, 21.4
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic [1:0] a, input logic [7:0] b, output logic [7:0] x, y, z);
  localparam logic [7:0] P [2] = '{5, 6};
  logic [7:0] m [64'h1000000000000000:64'h1000000000000003];
  assign m = '{default: b};
  assign x = P[a[0]];
  assign y = m[a];
  assign z = P[64'sh8000000000000000];
endmodule
