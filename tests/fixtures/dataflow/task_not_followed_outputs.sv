// @test: dataflow
// @desc: what a task that is not followed assigns is unknown after the call, not what it was before
// @lrm: VLX-DATAFLOW, 13.4.2
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic [3:0] a, output logic [3:0] y, z);
  logic [3:0] sum;
  task automatic add(input logic [2:0] n, output logic [3:0] left);
    left = 4'(n);
    if (n != 0) begin
      sum = sum + a;
      if (a[n[1:0]]) add(n - 3'd1, left);
    end
  endtask
  always_comb begin
    sum = 0;
    y = 4'd1;
    add(3'd3, y);
    z = sum;
  end
endmodule
