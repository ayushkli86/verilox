// @test: codegen
// @desc: elaborated output gives constants of an instance above their values and finds its functions and signals in the module that is written, also when equal parents differ in another child
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: VLX-EMIT, 23.6, 23.8, 23.10.1
// @top: top
package p;
  typedef struct packed {logic [3:0] hi; logic [3:0] lo;} pair_t;
endpackage

module leaf #(parameter int P = 1) (input logic [7:0] a, output logic [7:0] y);
  assign y = a + mid.W[1:0] + mid.S + mid.twice(a) + mid.g.half(a) + mid.K + P;
endmodule

module shadow (input logic [7:0] a, output logic [7:0] y);
  p::pair_t mid;
  assign mid = a;
  assign y = {mid.lo, mid.hi};
endmodule

module mid #(parameter int W = 5) (input logic [7:0] a, output logic [7:0] y);
  localparam logic signed [3:0] S = -4'sd3;
  enum logic [2:0] {J, K} state;
  wire [7:0] hi, r, s;
  assign state = J;
  assign hi = a + state;
  function automatic logic [7:0] twice(input logic [7:0] v);
    return v * W;
  endfunction
  if (1) begin : g
    function automatic logic [7:0] half(input logic [7:0] v);
      return v / W;
    endfunction
  end
  leaf u (.a(hi), .y(r));
  leaf v (.a(r), .y(s));
  shadow w (.a(s), .y(y));
endmodule

module top (input logic [7:0] a, output logic [7:0] x, y, z);
  mid m0 (.a(a), .y(x));
  mid m1 (.a(a), .y(y));
  mid #(6) m2 (.a(a), .y(z));
  defparam m0.v.P = 7;
endmodule
