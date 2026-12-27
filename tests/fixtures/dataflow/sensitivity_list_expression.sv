// @test: dataflow
// @desc: an operator in a sensitivity list only wakes the block when its result changes, W-SENSITIVITY; concatenations, inversions and a block that reads only that result are not reported
// @lrm: VLX-DATAFLOW, 9.4.2.1
// @top: top
// @expect: warning
// @diag: W-SENSITIVITY
module top (
  input logic a, b, input logic [3:0] v,
  output logic either, both, same, joined, other
);
  always @(a | b) either = a ^ b;
  always @(a or b) both = a ^ b;
  always @(a | b) same = !(a | b);
  always @({a, b}, ~v[0]) joined = a ^ b ^ v[0];
  always @(v == 4'd3 or a) other = v == 4'd3 ? a : v[0];
endmodule
