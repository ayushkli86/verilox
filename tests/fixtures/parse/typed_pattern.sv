// @test: parse
// @desc: assignment patterns with a type in front, also as targets, and casts at the start of a dimension or a pattern
// @lrm: 10.9, 6.24
package p;
  typedef struct packed {logic [2:0] w; logic en;} cfg_t;
endpackage
module top #(parameter type T = logic [3:0]) (input logic [3:0] a, output logic [3:0] y, z);
  localparam p::cfg_t K = p::cfg_t'{w: 4, en: 0};
  localparam int B = $bits(p::cfg_t'{w: 1, en: 0});
  localparam int A [2] = '{int'(3), 4};
  localparam T C = T'{default: '0};
  localparam X = int'{31: 1, default: 0};
  logic [int'(B)-1:0] v [int'(A[0])];
  logic [1:0] lo, hi;
  T pair;
  assign y = p::cfg_t'{a[2:0], a[3]}.w + type(y)'(a);
  always_comb begin
    pair = $bits(type(a)'(1));
    p::cfg_t '{pair[3:1], pair[0]} = type(K)'{default: a[0]};
    if (a == T'{0, 1, 0, 1}) z = T'{a[0], a[1], a[2], a[3]};
    else z = pair;
  end
endmodule
