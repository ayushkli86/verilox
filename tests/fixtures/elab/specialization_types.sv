// @test: elab
// @desc: parameter types and values that look alike are different specializations
// @lrm: 6.20.3, 6.20.2, 7.4.1, 27.5
// @top: top
module leaf #(parameter type T = logic) ();
  T x;
endmodule
module count #(parameter P = 1) ();
  localparam int HALF = int'(P / 4 * 8);
endmodule
module sub #(parameter int W = 4) ();
  typedef struct {logic [W-1:0] a; logic [3:0] b = W;} pair_t;
  typedef logic [W-1:0] word_t;
  leaf #(.T(word_t)) word ();
  leaf #(.T(pair_t)) pair ();
endmodule
module narrow #(parameter type T = logic) ();
  typedef logic [$bits(T)-2:0] less_t;
  if ($bits(T) > 1) narrow #(.T(less_t)) u ();
endmodule
module top ();
  typedef logic signed [3:0] nib_t;
  struct packed {logic a; logic [2:0] b;} l;
  struct packed {logic [2:0] a; logic b;} r;
  sub #(4) four ();
  sub #(5) five ();
  sub #(4) again ();
  leaf #(.T(logic signed [1:0][3:0])) whole ();
  leaf #(.T(nib_t [1:0])) elements ();
  leaf #(.T(type(l))) left ();
  leaf #(.T(type(r))) right ();
  leaf #(.T(enum logic [1:0] {A, B})) names ();
  leaf #(.T(logic [1:0])) bits ();
  count #(2) integral ();
  count #(2.0) real_value ();
  narrow #(.T(logic [2:0])) deep ();
endmodule
