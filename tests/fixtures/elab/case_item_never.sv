// @test: elab
// @desc: case items that no value of the selector matches are reported: labels out of its range, and x or z bits where they are no wildcards; labels with a name out of the range, labels of x only and unused code are not
// @lrm: VLX-LINT, 12.5, 12.5.1, 5.7.1
// @top: top
// @expect: warning
// @diag: W-CASE-NEVER
module top #(parameter bit BIG = 0) (
  input logic [1:0] sel, input logic signed [1:0] s, input logic [3:0] v, input logic a,
  output logic [7:0] y
);
  localparam logic [3:0] FAR = 4'd9, LOAD = 4'b1??0;
  always_comb
    case (sel)
      00: y[0] = 1'b0;
      01: y[0] = a;
      10: y[0] = 1'b1;
      default: y[0] = !a;
    endcase
  always_comb case (v) 4'b1?0?: y[1] = a; LOAD: y[1] = 1'b1; default: y[1] = 1'b0; endcase
  always_comb casez (v) 4'b1?0?: y[2] = a; 4'b0x0?: y[2] = 1'b1; default: y[2] = 1'b0; endcase
  always_comb case (s) -1: y[3] = a; 2: y[3] = 1'b1; default: y[3] = 1'b0; endcase
  always_comb case (sel) -1: y[4] = a; default: y[4] = 1'b0; endcase
  always_comb casex (v) 4'b1x0?: y[5] = a; default: y[5] = 1'b0; endcase
  always_comb case (v) 4'b1x0?: y[7] = a; default: y[7] = 1'b0; endcase
  always_comb
    case (sel)
      FAR: y[6] = a;
      2'bxx: y[6] = 1'bx;
      default: if (BIG) case (sel) 7: y[6] = a; endcase else y[6] = 1'b0;
    endcase
endmodule
