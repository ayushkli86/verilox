// @test: dataflow
// @desc: @* does not wait for what only a called function reads, W-SENSITIVITY; always_comb does, and so does a block that names it
// @lrm: VLX-DATAFLOW, 9.2, 9.4.2.2
// @top: top
// @expect: warning
// @diag: W-SENSITIVITY
module top (
  input logic a, k, input logic [3:0] v,
  output logic stale, deep, named, comb
);
  function automatic logic f(input logic p);
    return p & k;
  endfunction
  function automatic logic g(input logic p);
    return f(p) ^ v[1];
  endfunction
  always @* stale = f(a);
  always @* deep = g(a) ^ v[0];
  always @* named = f(a) | k;
  always_comb comb = g(a);
endmodule
