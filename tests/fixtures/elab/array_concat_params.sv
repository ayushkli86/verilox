// @test: elab
// @desc: array concatenations and other array values in parameters
// @lrm: 10.9, 7.4, 13.4.3
// @top: top
package p;
  typedef int pair_t [2];
  typedef struct {int a [2]; int b;} s_t;
  localparam s_t S = '{'{5, 6}, 7};
  function automatic pair_t f(int k);
    f = {k, k + 1};
  endfunction
endpackage
module sub #(parameter int A [2] = {1, 2}) (output int s);
  assign s = A[0] + A[1];
endmodule
module top import p::*; (output int s, t);
  localparam int T [4] = {1, 2, 3, 4};
  localparam logic [7:0] BYTES [3] = {4'hf, -4'sd1, '1};
  localparam string NAMES [2] = {"ab", "c"};
  localparam int JOINED [5] = {T[1:2], S.b, f(8)};
  localparam int NESTED [2][2] = {S.a, f(1)};
  localparam int MEMBER [2] = S.a;
  localparam int SLICE [1:0] = T[2+:2];
  localparam int CHOICE [2] = S.b == 7 ? {3, 4} : f(0);
  localparam int ONE = f(4)[1];
  sub a (.s(s));
  sub #(.A(CHOICE)) b (.s(t));
endmodule
