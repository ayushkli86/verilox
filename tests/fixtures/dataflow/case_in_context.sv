// @test: dataflow
// @desc: a case compares its selector and labels at the widest of them, as signed values when all are signed
// @lrm: VLX-DATAFLOW, 11.6.1, 12.5.1
// @top: top
// @expect: warning
// @diag: W-CASE-NEVER
module top (
  input logic [2:0] a, b, input logic signed [2:0] s,
  output logic carry, output logic [1:0] sign, kept, constant, output logic partly
);
  logic signed [2:0] minus;
  always_comb begin
    case (a + b)
      4'd8: carry = 1;
      default: carry = 0;
    endcase
    case (s)
      -1: sign = 1;
      3'b111: sign = 2;
      default: sign = 3;
    endcase
    minus = -1;
    case (minus)
      -1: constant = 1;
      default: constant = 2;
    endcase
    kept = 0;
    case (a[0])
      0: kept = 1;
      1: kept = 2;
    endcase
    case (a[0])
      0: partly = b[0];
      2: partly = b[1];
      default: partly = b[2];
    endcase
  end
endmodule
