// @test: parse
// @desc: ref, const ref and ref static arguments in an argument list and in a task body
// @lrm: 13.5.2, 13.3
module m;
  function automatic int first(const ref int a [4], ref static int n, input int k);
    return a[0] + k;
  endfunction
  task automatic t;
    const ref logic [3:0] a;
    ref logic [3:0] b, c;
    const int k = 1;
    b = a + k;
  endtask
endmodule
