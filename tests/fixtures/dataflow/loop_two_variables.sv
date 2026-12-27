// @test: dataflow
// @desc: a for header that declares two variables, one with the name of a signal, reverses a bus; the signal keeps its own driver
// @lrm: VLX-DATAFLOW, 12.7.1, 23.9
// @top: top
module top (input logic [5:0] a, output logic [5:0] y, output logic [2:0] j, n);
  always_comb
    for (int i = 0, j = 5; i < 6; i++, j--) y[j] = a[i];
  always_comb begin
    n = '0;
    for (int i = 0, m = 4; i < m; i++, m--) n += 3'(m) & {3{a[i]}};
  end
  assign j = a[2:0];
endmodule
