// @test: elab
// @desc: constant selects outside the bits or elements of a signal, in part or in whole, are reported; those that a constant condition, a jump or the end of a loop keeps from being used are not
// @lrm: VLX-LINT, 7.4.6, 11.5.1
// @top: top
// @expect: warning
// @diag: W-SELECT-RANGE
module top #(parameter int W = 8) (
  input logic en, input logic [7:0] a, input logic [0:3] up, input logic [3:0] mem [2], input logic [3:0] i,
  output logic [7:0] y, output logic [3:0] z, output logic [1:0] p, q, output logic [8:0] r
);
  logic [7:0] w;
  function automatic logic top_bit(input logic [7:0] x);
    if (W < 9) return x[0];
    return x[W];
  endfunction
  assign y[0] = a[8];
  assign y[1] = up[4];
  assign y[5:2] = mem[2];
  assign y[7:6] = a[W:W-1];
  assign z = a[9 -: 4];
  assign p[0] = W > 8 ? a[W] : a[0];
  assign p[1] = (W > 8 && a[8]) | a[i] | top_bit(a);
  assign r = a[0 +: 9];
  always_comb begin
    w = '0;
    w[8] = a[0];
    if (W > 8) w[W] = a[1];
    for (int k = 0; k < 8; k++) if (k > 0 && en) w[k - 1] = a[k];
    for (int k = 0; k < 16; k++) begin
      if (k == 8) break;
      w[k] = a[k];
    end
  end
  always_comb begin
    q = '0;
    for (int k = 0; k < i; k++) q[k] = a[k];
  end
endmodule
