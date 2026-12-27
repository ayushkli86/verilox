// @test: dataflow
// @desc: a loop whose bound a task changes between its runs is not unrolled for the first value
// @lrm: VLX-DATAFLOW, 12.7.1, 13.3
// @top: top
// @expect: warning
// @diag: W-LOOP-UNROLL
module top (input logic [3:0] a, output logic [3:0] y);
  int n;
  task bump;
    n = n + 1;
  endtask
  always_comb begin
    y = a;
    n = 1;
    for (int k = 0; k < 3; k++) begin
      for (int j = 0; j < n; j++) y = y ^ (a >> 1);
      bump;
    end
  end
endmodule
