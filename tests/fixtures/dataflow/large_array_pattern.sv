// @test: dataflow
// @desc: a pattern gives every element of an array with more than 65,536, also with a replication or a key
// @lrm: 10.9.1
// @top: top
module top (input logic clk, rst, input logic [16:0] a, input logic [7:0] b, output logic [7:0] p, q, r, s);
  localparam logic [7:0] P [70000] = '{0: 8'd1, default: 8'd5};
  localparam logic [7:0] R [70000] = '{70000{8'd6}};
  logic [7:0] m [0:99999];
  assign p = P[69999] ^ R[69999];
  assign m = '{default: b};
  assign q = m[99999];
  localparam logic [7:0] N [0:99999] = '{3: 8'd9, default: 8'd3};
  assign r = N[99999] ^ N[3] ^ b;
  logic [7:0] t [0:99999];
  always_ff @(posedge clk)
    if (rst) t <= '{default: b};
    else t[a] <= p;
  assign s = t[a];
endmodule
