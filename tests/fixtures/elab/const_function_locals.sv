// @test: elab
// @desc: constant functions give inner blocks their own variables and enum constants, and skip the parts of a target outside its variable
// @lrm: 13.4.3, 9.6, 7.4
// @top: top
module top;
  function automatic int leave(int n);
    begin : lp
      for (int i = 0; i < 10; i++) begin
        if (i == n) disable lp;
        leave = leave + 1;
      end
    end
  endfunction
  function automatic int own(int n);
    localparam int K = 7;
    typedef enum int {A = 4, B} e_t;
    e_t e;
    int t = 1;
    begin int t; t = n; end
    e = B;
    L: for (int i = 0; i < n; i++) own = i;
    return own + 10 * t + 100 * K + 1000 * e;
  endfunction
  function automatic logic [3:0] outside(int i);
    logic [3:0] a = 0;
    logic b [2];
    {a, b[i]} = 5'h1f;
    return a;
  endfunction
  function automatic int both(int n);
    logic [3:0] a = 1, b = 15;
    {a, b} += n;
    return {a, b};
  endfunction
  function automatic int known(int n);
    int b = 5;
    b /= n;
    return $isunknown(b);
  endfunction
  function automatic int missing(int n);
    byte m [2] = '{1, 2};
    return 5 + m[n] + n[40 + n];
  endfunction
  localparam int MISSING = missing(2);
  localparam int LEAVE = leave(3), OWN = own(4);
  localparam int BOTH = both(2), KNOWN = known(0);
  localparam logic [3:0] OUTSIDE = outside(5);
endmodule
