// @test: dataflow
// @desc: a loop starts at the constant a variable holds or an argument has; one that starts at a signal is not unrolled when it counts by two or counts something else too
// @lrm: VLX-DATAFLOW, 12.7.1, 13.4
// @top: top
// @expect: warning
// @diag: W-LOOP-UNROLL
module top (input logic [7:0] a, input logic [2:0] s, output logic [7:0] x, y, z, w);
  int lo;
  function automatic logic [7:0] from(input logic [7:0] v, input int first);
    from = 0;
    for (int i = first; i < 8; i++) from[i] = v[i];
  endfunction
  always_comb begin
    lo = 5;
    x = 0;
    for (int i = lo + 1; i < 8; i++) x[i] = a[i];
  end
  assign y = from(a, 6);
  always_comb begin
    z = 0;
    for (int i = s; i < 8; i += 2) z[i] = a[i];
  end
  always_comb begin
    w = 0;
    for (int i = s, n = 0; n < 4; i++, n++) w[n] = a[i];
  end
endmodule
