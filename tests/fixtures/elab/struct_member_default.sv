// @test: elab
// @desc: defaults of structure members in constant functions
// @lrm: 7.2.2, 13.4.3
// @top: top
module top #(parameter int N = 3) ();
  typedef struct {logic [3:0] a = N; logic [3:0] b = 4'd9;} u_t;
  typedef struct {u_t u [2]; bit [1:0] c = '1; int n; u_t w = '{1, 2};} n_t;
  function automatic int locals();
    u_t l;
    n_t j;
    n_t k [2];
    l.b = l.a;
    return {l.a, l.b, j.w.b, j.u[1].b, 2'b0, j.c, k[1].w.a};
  endfunction
  function automatic u_t result(input logic [3:0] x);
    result.a = x;
  endfunction
  function automatic int set();
    u_t l = '{default: 1};
    l.a = l.b + result(5).b;
    return l.a;
  endfunction
  localparam int LOCALS = locals(), RESULT = result(1).b, SET = set();
endmodule
