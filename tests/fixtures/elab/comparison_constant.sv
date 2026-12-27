// @test: elab
// @desc: comparisons with a constant that no value or every value fulfills are reported; bounds with a name in them and unused code are not
// @lrm: VLX-LINT, 11.4.4, 11.4.5, 11.6.1, 11.8.1
// @top: top
// @expect: warning
// @diag: W-CONST-COMPARE
// @diag: W-SIGN-LOST
module top #(parameter int MAX = 256, N = 4) (
  input logic [7:0] a, input logic signed [3:0] s, input logic [2:0] st, input logic [63:0] wide,
  input logic en, output logic [10:0] bad, output logic [9:0] good
);
  localparam logic [3:0] ERR = 4'd9;
  assign bad[0] = a > 8'd255;
  assign bad[1] = a >= 0;
  assign bad[2] = a < 0;
  assign bad[3] = st == ERR;
  assign bad[4] = st != 4'd8;
  assign bad[5] = s < 8;
  assign bad[6] = 16 > {1'b0, st};
  assign bad[7] = (a & 8'hf0) == 8'h0f;
  assign bad[8] = wide >= 0;
  assign bad[9] = a == -1;
  assign bad[10] = ~en == 1;
  assign good[0] = a < MAX;
  assign good[1] = s == -8;
  assign good[2] = a + 1 > 255;
  assign good[3] = N > 8 ? st == 4'd8 : st == 4'd7;
  assign good[4] = a == 8'd255;
  assign good[5] = s < 7;
  assign good[6] = s < a;
  assign good[7] = wide > 64'h7fff_ffff_ffff_ffff;
  assign good[8] = ~en == 8'hff;
  assign good[9] = (en - st[0]) == 2'd3;
endmodule
