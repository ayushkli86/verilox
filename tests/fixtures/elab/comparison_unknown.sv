// @test: elab
// @desc: == and != with a constant that has x or z bits never have one of the results; ==?, === and inside take or compare such bits
// @lrm: VLX-LINT, 11.4.5, 11.4.6, 11.4.13
// @top: top
// @expect: warning
// @diag: W-CONST-COMPARE
module top (input logic [3:0] a, input logic en, output logic [2:0] bad, output logic [3:0] good);
  localparam logic [3:0] ANY = 4'b1??0;
  assign bad[0] = a == 4'b1x00;
  assign bad[1] = ANY != a;
  assign bad[2] = en && a == 'z;
  assign good[0] = a ==? 4'b1x00;
  assign good[1] = a inside {4'b1?0?};
  assign good[2] = a === 4'bzzzz;
  assign good[3] = 1'b0 && a == 'x;
endmodule
