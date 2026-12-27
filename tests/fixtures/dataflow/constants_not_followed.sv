// @test: dataflow
// @desc: fixed inputs of values that are not followed, which read whole signals
// @lrm: VLX-DATAFLOW, 12.7.4
// @top: top
// @expect: warning
// @diag: W-LOOP-UNROLL
// @constant: top.a[3:2]=1
// @constant: top.b=5
module top (input logic [3:0] a, b, c, output logic [3:0] ones, y);
  always_comb begin
    logic [3:0] left;
    ones = '0;
    left = a ^ c;
    while (left != 0) begin
      ones = ones + left[0] + b;
      left = left >> 1;
    end
  end
  assign y = a & b;
endmodule
