// @test: dataflow
// @desc: a case item that a loop variable covers in some rounds only is not reported, one that is covered in all is
// @lrm: VLX-DATAFLOW, 12.5, 12.7.1
// @top: top
// @expect: warning
// @diag: W-CASE-COVERED
module top (input logic [1:0] s, input logic a, b, output logic [2:0] y);
  always_comb
    for (int i = 0; i < 3; i++)
      case (s)
        i: y[i] = a;
        2'd2: y[i] = b;
        2'd3: y[i] = 1;
        2'd3: y[i] = a;
        default: y[i] = 0;
      endcase
endmodule
