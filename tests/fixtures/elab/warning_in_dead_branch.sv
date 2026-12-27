// @test: elab
// @desc: width and select warnings follow constant guards, also with &, and look into case (1) with run-time labels
// @lrm: 12.4, 12.5
// @top: top
// @expect: warning
// @diag: W-SELECT-RANGE
module top #(parameter int W = 8) (
  input logic en, input logic [1:0] s, input logic [7:0] a, output logic [3:0] y, output logic x, z
);
  always_comb if (W == 4) y = a; else y = a[7:4];
  assign x = (W > 8) & en ? a[W] : 1'b0;
  always_comb begin
    z = 0;
    case (1'b1)
      s[0]: z = a[9];
      default: z = a[0];
    endcase
  end
endmodule
