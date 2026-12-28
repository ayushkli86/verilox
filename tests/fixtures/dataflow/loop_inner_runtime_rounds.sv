// @test: dataflow
// @desc: what an inner loop with a run-time number of rounds does may not happen in every round of the outer loop
// @lrm: VLX-DATAFLOW, 12.7.1, 12.8, 13.3
// @top: top
module top (input logic m, output logic [3:0] n, y);
  task automatic count(input logic m, output logic [3:0] f);
    f = 0;
    for (int k = 0; k < 2; k++) begin
      for (int j = 0; j < m; j++) return;
      f = 4'(k + 1);
    end
  endtask
  always_comb begin
    n = 0;
    for (int k = 0; k < 2; k++)
      for (int j = 0; j < m; j++) n = n + 1;
    count(m, y);
  end
endmodule
