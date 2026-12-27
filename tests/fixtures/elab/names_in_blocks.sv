// @test: elab
// @desc: imports and lets in functions and blocks, and names of the compilation unit after $unit
// @lrm: 26.3, 11.12, 23.8
// @top: top
package p;
  localparam int K = 9;
  typedef logic [2:0] t;
  function automatic logic [7:0] inc(input logic [7:0] x); return x + 8'd1; endfunction
endpackage
localparam int U = 3;
typedef logic [5:0] ut;
module top (input logic [7:0] a, output logic [7:0] y, z, w, u);
  localparam int U = 4;
  function automatic logic [7:0] f(input logic [7:0] n);
    import p::*;
    let twice(x) = x + x;
    t k;
    k = n[2:0];
    return 8'(twice(n) + K + k);
  endfunction
  assign y = f(a);
  always_comb begin : b
    import p::K;
    import p::inc;
    let more(x, c = 2) = 8'(x + K * c);
    z = 8'(inc(a) - K);
    w = more(a);
    if (a[0]) begin
      let low = w[3:0];
      w = more(a, 3) ^ low;
    end
  end
  $unit::ut q;
  assign q = 6'($unit::U + U), u = q;
endmodule
