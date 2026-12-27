// @test: dataflow
// @desc: modport ports with an expression are the bits of the interface they stand for: a part-select keeps its indices, a concatenation, a structure member, an element at a run-time index and a sum
// @lrm: VLX-DATAFLOW, 25.5
// @top: top
interface regs #(parameter int W = 8);
  typedef struct packed { logic [3:0] id; logic [3:0] len; } tag_t;
  logic [W-1:0] r;
  logic a, b;
  tag_t tag;
  logic [3:0] m [4];
  logic [1:0] at;
  modport low (output .n(r[W/2-1:0]), .f({a, b}), .id(tag.id));
  modport high (output .n(r[W-1:W/2]), .f(at), .id(tag.len));
  modport view (input .all({r, tag}), .word(m[at]), .next(r + 8'd1), .size(W));
endinterface

module put (interface p, input logic [3:0] x);
  assign p.n = x;
  assign p.f[1] = x[0], p.f[0] = x[1];
  assign p.id = ~x;
endmodule

module get (regs.view p, output logic [15:0] q, output logic [3:0] w,
            output logic [8:0] s, output logic top_bit);
  assign q = p.all, w = p.word, s = p.next;
  assign top_bit = p.all[p.size + 7];
endmodule

module top (input logic [3:0] x, y, z [4], output logic [15:0] q,
            output logic [3:0] w, output logic [8:0] s, output logic top_bit);
  regs i ();
  assign i.m = z;
  put u (.p(i.low), .x(x));
  put v (.p(i.high), .x(y));
  get g (.p(i), .*);
endmodule
