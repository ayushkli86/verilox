// @test: elab
// @desc: a constant function whose for header declares two variables with one type
// @lrm: 13.4.3, 12.7.1
// @top: top
module top;
  function automatic int spread(int n);
    spread = 0;
    for (int i = 0, j = n; i < j; i++, j--) spread += j - i;
  endfunction
  function automatic int wrap(int n);
    wrap = 0;
    for (logic [1:0] i = 1, j = 5, int k = n; k > 0; k--) wrap += i + j;
  endfunction
  localparam int S = spread(9);
  localparam int W = wrap(3);
  logic [S-1:0] d;
endmodule
