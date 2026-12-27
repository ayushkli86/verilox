// @test: dataflow
// @desc: a signal held at a value and read by a loop that was not unrolled is a constant of its own width
// @lrm: 12.7.1, VLX-CONST
// @top: top
// @constant: top.a=1
// @expect: warning
// @diag: W-LOOP-UNROLL
module top (input logic [3:0] a, b, output logic [3:0] s);
  always_comb begin
    s = 0;
    for (int i = 0; i < 4; i++)
      if (a[i]) i = 4;
      else s[i] = b[i];
  end
endmodule
