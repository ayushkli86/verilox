// @test: elab
// @desc: assignment patterns with a type in front and casts with a keyword in constant expressions
// @lrm: 10.9, 6.24.1, 6.24.3
// @top: top
package p;
  typedef struct packed {logic [7:0] w; logic en;} cfg_t;
  typedef logic [3:0] pair_t [2];
  typedef struct packed {cfg_t c; logic [1:0][1:0] n;} nest_t;
endpackage
module leaf #(parameter p::cfg_t C = p::cfg_t'{w: 1, en: 1}, parameter D = 0) ();
endmodule
module top #(parameter type T = logic [3:0]) ();
  import p::*;
  localparam cfg_t K = cfg_t'{w: 4, en: 0};
  localparam pair_t A = pair_t'{1, 2}, FROM_BITS = pair_t'(8'h5a);
  localparam nest_t N = nest_t'{c: cfg_t'{default: 1}, n: '{2'(1), 2}};
  localparam T G = T'{3: 1, default: 0};
  localparam int BITS = $bits(cfg_t'{w: 1, en: 0}), MEMBER = cfg_t'{w: 7, en: 0}.w;
  localparam U = cfg_t'{w: 4, en: 1}, V = int'{31: 1, default: 0}, W = {T'{4{1'b1}}, 4'd0};
  localparam cfg_t CHOICE = K.en ? cfg_t'{1, 1} : cfg_t'{2, 1};
  localparam int LIST [2] = '{int'(3), byte'(260)};
  localparam CONST = const'(BITS + 3), LIKE = type(K)'(-1);
  logic [int'(K.w)-1:0] v [int'(2)];
  function automatic int f(int n);
    logic [3:0] hi, lo;
    '{hi, lo} = pair_t'{n, n + 1};
    pair_t'{lo, hi} = '{hi, lo};
    return {hi, lo};
  endfunction
  localparam int TARGETS = f(3);
  leaf #(.C(cfg_t'{w: 9, en: 0}), .D(T'{default: 1})) u ();
endmodule
