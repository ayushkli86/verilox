// @test: dataflow
// @desc: defaults of structure members are what variables start with
// @lrm: VLX-DATAFLOW, 7.2.2
// @top: top
package p;
  typedef struct {logic [3:0] a = 4'd5; logic [3:0] b;} s_t;
endpackage
module top (input logic clk, input logic [3:0] d, output logic [3:0] q, r, y0, y1, y2, y3, y4,
            output p::s_t o);
  typedef struct {logic [3:0] a = 4'd3; logic [3:0] b = 4'd9;} u_t;
  p::s_t v;
  u_t w, m [2], given = '{default: 0};
  function automatic u_t f(input logic [3:0] x);
    f.a = x;
  endfunction
  always_ff @(posedge clk) begin
    v.a <= d;
    v.b <= d;
    o.a <= d;
  end
  assign o.b = d;
  assign q = v.a;
  assign r = v.b;
  assign y0 = w.a;
  assign y1 = m[1].b;
  assign y2 = f(d).b ^ given.b;
  always_comb begin
    automatic u_t l;
    l.a = d;
    y3 = l.a + l.b;
  end
  always_comb begin
    u_t fixed;
    y4 = fixed.b;
  end
endmodule
