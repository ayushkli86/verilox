// @test: dataflow
// @desc: a pointer in Gray code can cross bit by bit: from a shift, a function, a loop over the bits and under an enable; one with a wrong bit is skewed
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: ok
module sync (input logic clk, input logic [3:0] d, output logic [3:0] q);
  logic [3:0] m;
  always_ff @(posedge clk) begin m <= d; q <= m; end
endmodule
module top (input logic ca, cb, rst_n, en, output logic [3:0] q [5]);
  logic [3:0] bin, next, shifted, called, looped, enabled, wrong, bits;
  function automatic logic [3:0] gray(input logic [3:0] b);
    return b ^ (b >> 1);
  endfunction
  assign next = bin + 1;
  assign bits[3] = bin[3];
  for (genvar i = 0; i < 3; i++) assign bits[i] = bin[i + 1] ^ bin[i];
  always_ff @(posedge ca or negedge rst_n)
    if (!rst_n) {bin, shifted} <= '0;
    else {bin, shifted} <= {next, (next >> 1) ^ next};
  always_ff @(posedge ca) called <= gray(next);
  always_ff @(posedge ca) looped <= bits;
  always_ff @(posedge ca) if (en) enabled <= {bin[3], bin[3:1] ^ bin[2:0]};
  always_ff @(posedge ca) wrong <= {bin[3], bin[3:1] ^ {bin[2:1], bin[3]}};
  sync u_shifted (.clk(cb), .d(shifted), .q(q[0]));
  sync u_called (.clk(cb), .d(called), .q(q[1]));
  sync u_looped (.clk(cb), .d(looped), .q(q[2]));
  sync u_enabled (.clk(cb), .d(enabled), .q(q[3]));
  sync u_wrong (.clk(cb), .d(wrong), .q(q[4]));
endmodule
