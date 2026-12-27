// @test: dataflow
// @desc: a register that also loads on the edge of its block's asynchronous reset is reported, whether it is assigned outside the reset or the edge and the test disagree, and then has no asynchronous reset; so is one with two edges that it does not test, and one that needs two edges for its reset, which it keeps; a reset tested in the else branch is the reset
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: warning
// @diag: W-RESET-STYLE
module top (
  input  logic clk, rst_n, rst, load, d, e,
  output logic q, outside, opposite, unclear, loaded, last, fixed, both, mixed, beside, step, done
);
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) q <= 1'b0;
    else q <= d;
    outside <= e;
    fixed <= 1'b1;
  end
  always_ff @(posedge clk or negedge rst)
    if (rst) opposite <= 1'b0;
    else opposite <= d;
  always_ff @(posedge clk or posedge rst) unclear <= d;
  always_ff @(posedge clk or posedge load)
    if (load) loaded <= e;
    else loaded <= d;
  always_ff @(posedge clk or negedge rst_n) begin
    last <= d;
    if (rst_n == 1'b0) last <= 1'b0;
  end
  always_ff @(posedge clk or posedge rst or posedge load)
    if (rst & load) both <= 1'b0;
    else both <= d;
  always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n || e) mixed <= 1'b0;
    else mixed <= d;
    beside <= e;
  end
  always_ff @(posedge clk or negedge rst_n)
    if (rst_n) {done, step} <= {step, 1'b1};
    else {done, step} <= 2'b00;
endmodule
