// @test: elab
// @desc: assignments and increments inside expressions of constant functions: their value, which operands are evaluated, and initial values, conditions and results with them
// @lrm: 13.4.3, 11.3, 11.4.2
// @top: top
module top;
  function automatic int chain(int n);
    int a, b, c;
    a = (b = (c = n + 1) * 2) + 1;
    return a * 10000 + b * 100 + c;
  endfunction
  function automatic int skip(int n);
    int b = 1;
    if (n > 3 && (b = 7) > 2) b++;
    if (n > 30 && (b = 9) > 2) b = 0;
    if (n > 3 || (b = 20) > 2) b += 10;
    n = n > 3 ? b++ : b--;
    return n * 100 + b;
  endfunction
  function automatic int count(int n);
    int k = n--, s = 0;
    while (n-- > 0) s += k;
    repeat (k + 1) s++;
    return s++ * 10 + n;
  endfunction
  function automatic real twice(real r);
    real s;
    s = (r += 0.25) * 2;
    return s + r++;
  endfunction
  localparam int CHAIN = chain(4);  // 111005
  localparam int SKIP = skip(4);    // 1819
  localparam int COUNT = count(3);  // 99
  localparam real TWICE = twice(1.0);
endmodule
