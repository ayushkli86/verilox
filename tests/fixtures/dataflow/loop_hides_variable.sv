// @test: dataflow
// @desc: the variable a loop declares hides one from outside, which keeps its value
// @lrm: VLX-DATAFLOW, 12.7.1, 12.7.3, 6.21
// @top: top
module top (input logic [1:0] a, output logic [1:0] x, y, output logic [2:0] z);
  logic [1:0] n;
  int k;
  always_comb begin
    n = a;
    k = 3;
    x = 0;
    z = 0;
    for (int n = 0; n < 2; n++) y[n] = ~a[n];
    foreach (y[k]) y[k] = !y[k];
    for (int t = 0; t < n; t++) x = t[1:0];
    for (int t = 0; t < k; t++) z[t] = a[0];
  end
endmodule
