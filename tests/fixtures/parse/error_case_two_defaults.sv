// @test: parse
// @desc: a case has one default
// @lrm: 12.5
// @top: top
// @expect: error
// @diag: E-EXPECTED-TOKEN
module top (input logic [1:0] a, output logic y);
  always_comb
    case (a)
      0: y = 0;
      default: y = 1;
      default: y = 0;
    endcase
endmodule
