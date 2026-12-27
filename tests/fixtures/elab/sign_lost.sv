// @test: elab
// @desc: a signed operand that an unsigned one makes unsigned is reported where it is extended, ordered, divided or shifted right, also with +=; not where the bits stay the same or are cut off, it is never negative, counts a loop or everything is signed
// @lrm: VLX-LINT, 11.4.3, 11.4.4, 11.8.1, 11.8.2
// @top: top
// @expect: warning
// @diag: W-SIGN-LOST
// @diag: W-UNFOLLOWED
module top (
  input logic signed [3:0] a, b, input logic [3:0] u, input logic [7:0] w, input logic ci, input logic [31:0] n,
  output logic signed [7:0] sum, inc, pick, half, third, output logic [2:0] cmp,
  output logic signed [7:0] all, bits, carry, cast, mask, output logic [3:0] low, output logic [1:0] same,
  output logic [7:0] added, ones, output logic top, less
);
  assign sum = a + b + ci;
  assign inc = -a + 1'b1;
  assign pick = ci ? a : u;
  assign half = (a >>> 1) + w;
  assign third = a / u;
  assign cmp = {a < u, u >= a, a == w};
  assign all = a + b + 4'sd1;
  assign bits = a[3:0] + w;
  assign carry = a + $signed({1'b0, ci});
  assign cast = signed'(a - u);
  assign mask = a & u;
  assign low = a + u;
  assign same = {a == u, $signed({1'b0, u}) < w};
  always_comb begin
    added = w;
    added += a;
    ones = 8'd0;
    for (int i = 0; i < n; i++) ones[i[2:0]] = 1'b1;
  end
  assign top = (a & 'h8) != 0;
  assign less = real'(a) < real'(w);
endmodule
