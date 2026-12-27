// @test: elab
// @desc: a constant function is known in the parameter and port lists of its module and before its declaration in a module or package
// @lrm: 13.4.3, 23.2.2, 23.9, 26.3
// @top: top
package p;
  localparam int OFS = 4;
  localparam int K = sum(3);
  function automatic int sum(input int n);
    return n + OFS;
  endfunction
endpackage

module counter #(
    parameter N = 9,
    parameter W = bits_for(N)
) (
    output logic [bits_for(N)-1:0] q,
    output logic [W-1:0] r
);
  localparam int TWICE = twice(W);
  logic [TWICE-1:0] t;
  function automatic integer bits_for(input integer v);
    begin
      bits_for = 0;
      while (v > 0) begin
        bits_for = bits_for + 1;
        v = v >> 1;
      end
    end
  endfunction
  generate
    function automatic int twice(input int v);
      return 2 * v;
    endfunction
  endgenerate
  if (twice(2) == 4) begin : g
    logic [twice(3)-1:0] s;
  end
  assign {q, r} = '1;
endmodule

module old (a, y);
  parameter DEPTH = 17;
  input [clogb2(DEPTH)-1:0] a;
  output y;
  assign y = ^a;
  function integer clogb2(input integer v);
    for (clogb2 = 0; v > 1; clogb2 = clogb2 + 1) v = (v + 1) / 2;
  endfunction
endmodule

module top (
    input logic [4:0] a, output logic [4:0] q, r, output logic [3:0] s, t,
    output logic y, output logic [p::K-1:0] k
);
  counter #(.N(20)) c0 (.q, .r);
  counter c1 (.q(s), .r(t));
  old #(20) o (.a, .y);
  assign k = '0;
endmodule
