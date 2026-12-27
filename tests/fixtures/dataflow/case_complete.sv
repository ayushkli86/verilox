// @test: dataflow
// @desc: a case is complete when its labels cover what the selector can be, with wildcards, ranges, signed values and a selector that some values do not reach; one that leaves a value out is not
// @expect: warning
// @diag: W-LATCH-INFERRED
// @lrm: VLX-DATAFLOW, 12.5.1, 12.5.4, 11.4.13
// @top: top
module top (input logic [2:0] s, input logic signed [2:0] g, input logic [3:0] a,
            output logic [3:0] z, x, inside_, range, negative, reduced, open, gap);
  always_comb casez (s)
    3'b1??: z = a;
    3'b01?: z = ~a;
    3'b001: z = 4'd1;
    3'b000: z = 4'd0;
  endcase
  always_comb casex (s) 3'b1xx: x = a; 3'b0?x: x = ~a; endcase
  always_comb case (s) inside 3'b?0?: inside_ = a; 3'b?1?: inside_ = ~a; endcase
  always_comb case (s) inside
    0: range = a;
    [1:5]: range = ~a;
    3'b11?: range = 4'd3;
  endcase
  always_comb case (g) inside [-4:-1]: negative = a; [0:3]: negative = ~a; endcase
  always_comb case (s % 3) 0: reduced = a; 1: reduced = ~a; 2: reduced = 4'd3; endcase
  always_comb casez (s) 3'b1??: open = a; 3'b01?: open = ~a; 3'b001: open = 4'd1; endcase
  always_comb case (s) inside 0: gap = a; [2:7]: gap = ~a; endcase
endmodule
