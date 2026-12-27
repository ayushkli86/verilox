// @test: dataflow
// @desc: a variable of the module that a loop counts in drives what reads it outside the loop's procedure
// @lrm: VLX-DATAFLOW, 12.7.1, 13.3
// @top: top
module top (input logic [3:0] a, input logic clk, output int first, n, z, output logic [3:0] y);
  integer i, j, k;
  always_comb for (first = 0; first < 4; first = first + 1) if (a[first]) break;
  always_comb for (i = 0; i < 4; i = i + 1) y[i] = a[3-i];
  assign n = i;
  task clear;
    for (j = 0; j < 4; j = j + 1);
  endtask
  always_comb begin
    j = a;
    clear;
    z = j;
  end
  logic [3:0] q, r;
  always @(posedge clk) for (k = 0; k < 4; k = k + 1) q[k] <= a[k];
  always @(posedge clk) for (k = 0; k < 4; k = k + 1) r[k] <= q[k];
endmodule
