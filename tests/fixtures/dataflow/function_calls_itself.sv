// @test: dataflow
// @desc: a function that calls itself, also through another one, stays a call; one that only uses it is followed
// @lrm: VLX-DATAFLOW, 13.4.2
// @top: top
// @expect: ok
module top (input logic [3:0] a, output logic [3:0] y, z, w);
  function automatic logic [3:0] ones(input logic [3:0] x);
    if (x == 0) return 0;
    return ones(x >> 1) + x[0];
  endfunction
  function automatic logic [3:0] even(input logic [3:0] n);
    return n == 0 ? 4'd1 : odd(n - 4'd1);
  endfunction
  function automatic logic [3:0] odd(input logic [3:0] n);
    return n == 0 ? 4'd0 : even(n - 4'd1);
  endfunction
  function automatic logic [3:0] twice(input logic [3:0] x);
    return ones(x) << 1;
  endfunction
  assign y = ones(a);
  assign z = even(a);
  assign w = twice(a);
endmodule
