// @test: codegen
// @desc: rtlil where each item of an array concatenation is one element, or the elements of an array
// @lrm: VLX-RTLIL, 10.9, 7.4
// @top: top
module sub (input logic [7:0] p [2], output logic [7:0] q);
  assign q = p[0] ^ p[1];
endmodule
module top (input logic [7:0] i, input logic signed [3:0] n, input logic c,
            output logic [7:0] y, z, v, w, x, q);
  typedef logic [7:0] pair_t [2];
  function automatic pair_t pair(input pair_t p, input logic [3:0] k);
    return {p[1], k};
  endfunction
  logic [7:0] a [0:1], b [0:1], wide [0:4];
  logic [7:0] m [2][2];
  pair_t r;
  logic signed [3:0] s [1:0];
  assign a = {n, '1};
  assign b = {i, '0};
  assign s = {n, i[3:0]};
  assign wide = {{i[3:0], n}, a, s};
  assign r = pair({i, n}, i[7:4]);
  always_comb m = c ? {a, b} : {b, a};
  assign y = wide[0];
  assign z = wide[2];
  assign v = wide[4];
  assign w = r[1];
  assign x = m[0][0];
  sub u (.p({n, i[1:0]}), .q(q));
endmodule
