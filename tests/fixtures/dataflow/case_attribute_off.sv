// @test: dataflow
// @desc: a full_case attribute counts when its value is not 0
// @lrm: VLX-DATAFLOW, 5.12, 12.5
// @top: top
// @expect: warning
// @diag: W-LATCH-INFERRED
module top (input logic [1:0] s, input logic a, b, output logic x, y);
  always @*
    (* full_case = 0 *) case (s)
      2'd0: x = a;
      2'd1: x = b;
    endcase
  always @*
    (* full_case = 1, parallel_case *) case (s)
      2'd0: y = a;
      2'd1: y = b;
    endcase
endmodule
