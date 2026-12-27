// @test: elab
// @desc: a condition that an earlier one of an else if or ?: chain repeats, or a case item without a constant that does, is never true
// @lrm: VLX-LINT, 11.4.11, 12.4, 12.5
// @top: top
// @expect: warning
// @diag: W-COND-COVERED
// @diag: W-CASE-COVERED
module top (
  input logic a, b, c, input logic [3:0] w, x, y, z,
  output logic [3:0] q, r, s, t
);
  always_comb
    if (a) q = w;
    else if (b && c) q = x;
    else if ((a)) q = y;
    else q = z;
  assign r = a ? w : b ? x : ((b) ? y : z);
  always_comb
    case (1'b1)
      a: s = w;
      b: s = x;
      a, c: s = y;
      default: s = z;
    endcase
  always_comb begin
    if (a) t = w;
    else if (b) begin
      if (a) t = x;
      else t = y;
    end else t = !a ? z : x;
    if (a) t = t + 4'd1;
  end
endmodule
