// @test: dataflow
// @desc: an item of a case in a function that an earlier one covers
// @lrm: VLX-DATAFLOW, 12.5, 13.4
// @top: top
// @expect: warning
// @diag: W-CASE-COVERED
module top (input logic [1:0] s, output logic [1:0] y);
  function automatic logic [1:0] f(input logic [1:0] s);
    case (s)
      2'd0: f = 1;
      2'd1: f = 2;
      2'd0: f = 3;
      default: f = 0;
    endcase
  endfunction
  assign y = f(s);
endmodule
