// @test: dataflow
// @desc: a cast to fewer bits keeps the sign the operands get from the whole expression
// @lrm: VLX-DATAFLOW, 6.24, 11.8
// @top: top
// @expect: warning
// @diag: W-SIGN-LOST
module top (output logic [3:0] mixed, product, shifted, all_signed);
  logic [7:0] u;
  logic signed [7:0] three;
  logic signed [1:0] s;
  always_comb begin
    u = 5;
    three = 3;
    s = -1;
    mixed = 4'(u ^ (three * s));
    product = 4'(u * (three + s));
    shifted = 4'(u | ((three * s) >>> 4));
    all_signed = 4'(three ^ (three * s));
  end
endmodule
