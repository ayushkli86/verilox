// @test: codegen
// @desc: the default of a structure member is no start value in rtlil of bits that an assignment or an instance drives
// @lrm: VLX-RTLIL, 7.2.2
// @top: top
typedef struct {logic a = 1; logic b;} pair_t;
module sub (input logic f, output pair_t o);
  assign o = '{f, f};
endmodule
module top (input logic clk, i, output logic p, q, r);
  logic f = 0;
  pair_t own, given, kept;
  always_ff @(posedge clk) f <= i;
  always_ff @(posedge clk) kept.a <= i;
  assign own = '{f, f};
  sub u (.f, .o(given));
  assign p = own.a, q = given.b, r = kept.a;
endmodule
