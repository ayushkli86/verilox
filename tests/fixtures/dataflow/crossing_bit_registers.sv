// @test: dataflow
// @desc: a vector that is stored in one flip-flop module for each bit is one signal: a binary count is skewed, also when its bits have names of their own and one register loads them, and one in Gray code is not
// @lrm: VLX-DATAFLOW, 9.4.2, 27.4
// @top: top
module dff (input logic c, d, output logic q);
  always_ff @(posedge c) q <= d;
endmodule
module top (input logic ca, cb, output logic [2:0] o, p,
            output logic [1:0] r);
  logic [2:0] count, gray, m, n;
  logic low, high;
  logic [1:0] k;
  wire [2:0] next = count + 3'd1;
  wire [2:0] code = count ^ (count >> 1);
  for (genvar i = 0; i < 3; i++) begin : bits
    dff u_count (ca, next[i], count[i]);
    dff u_gray (ca, code[i], gray[i]);
  end
  always_ff @(posedge cb) begin m <= count; o <= m; end
  always_ff @(posedge cb) begin n <= gray; p <= n; end
  always_ff @(posedge ca) {high, low} <= {high, low} + 2'd1;
  always_ff @(posedge cb) begin k <= {high, low}; r <= k; end
endmodule
