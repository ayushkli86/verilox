// @test: dataflow
// @desc: Gray code is seen in reductions of two bits, behind a register that only delays it, chosen in the next value and in each element of an array
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: ok
module sync (input logic clk, input logic [3:0] d, output logic [3:0] q);
  logic [3:0] m;
  always_ff @(posedge clk) begin m <= d; q <= m; end
endmodule
module top (input logic ca, cb, rst, en, output logic [3:0] q [5]);
  logic [3:0] bin, next, reduced, delayed, chosen, chosen_next;
  logic [1:0][3:0] channels;
  assign next = bin + 1;
  assign chosen_next = en ? next ^ (next >> 1) : chosen;
  always_ff @(posedge ca) begin
    for (int i = 0; i < 3; i++) reduced[i] <= ^next[i +: 2];
    reduced[3] <= next[3];
    chosen <= chosen_next;
    if (rst) {bin, delayed} <= '0;
    else {bin, delayed} <= {next, reduced};
  end
  always_ff @(posedge ca) channels[0] <= bin ^ (bin >> 1);
  always_ff @(posedge ca) if (en) channels[1] <= next ^ (next >> 1);
  sync u_reduced (.clk(cb), .d(reduced), .q(q[0]));
  sync u_delayed (.clk(cb), .d(delayed), .q(q[1]));
  sync u_chosen (.clk(cb), .d(chosen), .q(q[2]));
  sync u_low (.clk(cb), .d(channels[0]), .q(q[3]));
  sync u_high (.clk(cb), .d(channels[1]), .q(q[4]));
endmodule
