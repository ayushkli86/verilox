// @test: dataflow
// @desc: a static variable that changes has an unknown value when it is declared, one that never changes keeps its initial value
// @lrm: VLX-DATAFLOW, 6.21, 13.4.2
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic clk, input logic [3:0] a, output logic [3:0] total, moved);
  function automatic logic [3:0] add(input logic [3:0] x);
    static logic [3:0] sum = 0;
    sum = sum + x;
    return sum;
  endfunction
  function automatic logic [3:0] move(input logic [3:0] x);
    static logic [3:0] by = 3;
    return x + by;
  endfunction
  always_ff @(posedge clk) total <= add(a);
  assign moved = move(a);
endmodule
