// @test: elab
// @desc: an operator with the same operand twice, as it is written, is reported, also in a chain of one operator; operands that only a parameter, a loop or a macro makes equal are not
// @lrm: VLX-LINT, 11.4
// @top: top
// @expect: warning
// @diag: W-SAME-OPERANDS
`define MAX(a, b) ((a) > (b) ? (a) : (b))
`define LOW 8'h0f
`define ALSO 8'h0f
module inv (input logic a, output logic y);
  assign y = !a;
endmodule
module top #(parameter int N = 0) (
  input logic [7:0] a, b, tag, output logic [4:0] bad, output logic [9:0] good
);
  function logic f(input logic p, q);
    return p && q && p;
  endfunction
  assign bad[0] = (a[0] & b[0]) | (a[1] & b[1]) | (a[1]&b[1] /* a[2] */);
  assign bad[1] = tag == (tag);
  assign bad[2] = f(a[0], b[0]);
  always_comb begin
    automatic logic [7:0] sum = a + b;
    bad[4] = sum[0] ^ sum[1] ^ sum[0];
  end
  inv u (.a(a[1] ^ b[1] ^ a[1]), .y(bad[3]));
  for (genvar i = 0; i < 4; i++) begin : g
    assign good[i] = a[i] ^ a[N];
  end
  assign good[4] = N == N;
  assign good[5] = `MAX(a, a) == b;
  assign good[6] = (a & `LOW) == 0 || (a & `ALSO) == 0;
  assign good[7] = a[0] & b[0] | a[0] & b[1];
  assign good[8] = f(a[0], 1'b1) ^ f(a[0], 1'b1);
  assign good[9] = a - b == b - a;
endmodule
