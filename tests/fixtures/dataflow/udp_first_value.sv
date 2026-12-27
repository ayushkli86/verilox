// @test: dataflow
// @desc: a primitive whose output leaves its first value once and for all, with and without an initial value
// @expect: warning
// @lrm: VLX-DATAFLOW, 29
// @diag: W-UNFOLLOWED
// @top: top
primitive once (output reg q, input c);
  initial q = 1'b1;
  table
    r : ? : 0;
    f : ? : -;
  endtable
endprimitive

primitive follow (output reg q, input d, c);
  table
    0 r : ? : 1;
    1 r : ? : 0;
    ? (?0) : ? : -;
  endtable
endprimitive

primitive stuck (output reg q, input c);
  table
    r : 0 : 1;
    f : ? : -;
  endtable
endprimitive

module top (input clk, d, output p, q, s);
  once u (p, clk);
  follow v (q, d, clk);
  stuck w (s, clk);
endmodule
