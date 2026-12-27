// @test: elab
// @desc: constant functions keep real results, variables and array elements; a compound assignment with a real is rounded after it; casts to real; x bits count as zero
// @lrm: 13.4.3, 11.4
// @top: top
module top;
  function automatic real half(real a); return a / 2; endfunction
  function automatic real sum(int n);
    real s = 0, r [2];
    r[0] = 1.5;
    r[1] = 2.5;
    for (int i = 0; i < n; i++) s += 0.5;
    s++;
    r[1] *= 2;
    return s + r[0] + r[1];
  endfunction
  function automatic int scale(int n);
    real q [2][2];
    q[0] = '{1.0, 2.0};
    q[1] = q[0];
    n *= 1.5;
    return n * 10 + q[1][1];
  endfunction
  localparam int A = half(5.0) * 10;
  localparam int SCALE = scale(5);  // 82
  localparam real S = sum(5), R = real'(3) / 2, X = 4'b1x01;
endmodule
