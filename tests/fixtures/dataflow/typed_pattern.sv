// @test: dataflow
// @desc: assignment patterns with a type in front as operands, arguments, results and values of arrays
// @lrm: VLX-DATAFLOW, 10.9, 6.24
// @top: top
package p;
  typedef struct packed {logic [3:0] f, g;} st;
  typedef logic [3:0] pair_t [2];
endpackage
module sub (input p::st s, output logic [3:0] y);
  assign y = s.f;
endmodule
module top import p::*; (input logic [3:0] a, b, input logic s,
                         output st y, w, output logic [3:0] z, m, t, output logic q,
                         output logic [7:0] u, c);
  pair_t r;
  function automatic st swap(input st x);
    return st'{f: x.g, g: x.f};
  endfunction
  assign y = p::st'{f: a, g: b};
  assign z = st'{f: a, g: b ^ a}.g;
  assign w = swap(st'{f: a, default: 1});
  assign q = {a, b} == st'{b, a};
  assign u = {st'{a, b}.g, 4'd0} | st'({b, a});
  assign c = st'(s ? '{f: a, g: 1} : '{default: b});
  assign m = r[s];
  sub v (.s(st'{f: b, g: 0}), .y(t));
  always_comb r = s ? pair_t'{b, a} : pair_t'({a, b});
endmodule
