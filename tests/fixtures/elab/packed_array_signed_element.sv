// @test: elab
// @desc: elements of a named signed type are signed, the packed array of them is not
// @lrm: 7.4.1, 11.8.1
// @top: top
package p;
  typedef logic signed [3:0] nib_t;
  typedef nib_t [1:0] pair_t;
  typedef logic signed [1:0][3:0] whole_t;
  typedef struct packed signed {logic [1:0] hi, lo;} s_t;
  typedef enum logic signed [3:0] {LOW = -4'sd8, HIGH = 4'sd7} e_t;
  typedef struct packed {nib_t [1:0] v; whole_t w;} r_t;
  localparam nib_t [1:0] N = 8'hF0;
  localparam pair_t [1:0] Q = 16'hF0E1;
  localparam whole_t [1:0] W = 16'hF0E1;
  localparam s_t [1:0] S = 8'hF0;
  localparam e_t [1:0] E = 8'h87;
  localparam r_t R = 16'hF0E1;
  localparam nib_t [1:0] A [2] = '{8'hF0, 8'h0E};
endpackage
module top #(parameter type T = logic signed [3:0]) ();
  import p::*;
  localparam T [1:0] G = 8'hF0;
  localparam int ARRAY = N, ELEMENT = N[1], PART = N[1:1], BITS = N[1][3:0], BIT = N[1][3];
  localparam int OUTER = Q[1], INNER = Q[1][1], WHOLE = W[1], IN_WHOLE = W[1][1];
  localparam int STRUCT = S[1], STRUCTS = S, ENUM = E[1], ENUMS = E, GENERIC = G[1];
  localparam int MEMBER = R.v, IN_MEMBER = R.v[1], WHOLE_MEMBER = R.w, UNPACKED = A[1][0];
  localparam bit LESS = N[1] < 0, NOT_LESS = N < 0, MIXED = N[1] < N;
  localparam bit SAME = type(nib_t [1:0]) == type(logic [1:0][3:0]);
  nib_t [1:0] n;
  whole_t w;
  s_t [1:0] s;
endmodule
