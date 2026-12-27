// @test: elab
// @desc: an array of more than 65536 elements in a constant function is reported and leaves the result unknown
// @lrm: 13.4.3, 7.4
// @top: top
// @expect: error
// @diag: E-ELAB-LIMIT
module top;
  function automatic logic [7:0] last(int n);
    logic [7:0] m [0:n];
    for (int i = 0; i <= n; i++) m[i] = i[7:0];
    return m[n];
  endfunction
  localparam logic [7:0] FITS = last(4999);
  localparam logic [7:0] OVER = last(70000);
endmodule
