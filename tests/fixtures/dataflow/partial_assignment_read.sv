// @test: dataflow
// @desc: a variable that a path does not assign is read with the value it had before, by blocking assignments after it, in latches and registers
// @expect: warning
// @diag: W-LATCH-INFERRED
// @lrm: VLX-DATAFLOW, 10.4.1, 10.4.2, 9.2.2
// @top: top
module top (input logic clk, a, b, input logic [3:0] d,
            output logic [3:0] kept, inverted, count, next, mixed);
  always_comb begin
    if (a) kept = d;
    inverted = ~kept;
  end
  always_ff @(posedge clk) begin
    if (a) count = count + d;
    next <= ~count;
  end
  always_ff @(posedge clk) begin
    mixed = 0;
    if (b) mixed <= d;
  end
endmodule
