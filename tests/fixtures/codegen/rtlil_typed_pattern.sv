// @test: codegen
// @desc: rtlil of assignment patterns with a type in front and as targets
// @lrm: VLX-RTLIL, 10.9, 6.24
// @top: top
module top (input logic clk, s, input logic [3:0] a, b, output logic [7:0] y, w, c,
            output logic [3:0] z, m, t0, t1, q0, q1, output logic q);
  typedef struct packed {logic [3:0] f, g;} st;
  typedef logic [3:0] pair_t [2];
  pair_t r;
  assign y = st'{f: a, g: b};
  assign z = st'{f: a, g: b ^ a}.g;
  assign w = {st'{a, b}.g, 4'd0} | st'({b, a});
  assign c = type(y)'(s ? st'{f: a, g: 1} : st'{default: b});
  assign q = {a, b} == st'{b, a};
  assign m = r[s];
  always_comb begin
    r = s ? pair_t'{b, a} : pair_t'({a, b});
    pair_t'{t0, t1} = r;
  end
  always_ff @(posedge clk) '{q0, q1} <= st'{q1, a};
endmodule
