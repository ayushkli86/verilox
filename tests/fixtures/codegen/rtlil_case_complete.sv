// @test: codegen
// @desc: rtlil of a case whose labels cover every value, and of a unique if, has no latch
// @lrm: VLX-RTLIL, 12.4.2, 12.5.1, 12.5.4
// @top: top
module top (input logic [1:0] s, input logic [3:0] a, output logic [3:0] range, reduced, one);
  always_comb case (s) inside
    2'b00: range = a;
    [2'd1:2'd2]: range = ~a;
    2'b?1: range = 4'd3;
  endcase
  always_comb case (s / 2) 0: reduced = a; 1: reduced = ~a; endcase
  always_comb unique if (s == 0) one = 4'd0; else if (s != 0) one = a;
endmodule
