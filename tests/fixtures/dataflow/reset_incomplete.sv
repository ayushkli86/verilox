// @test: dataflow
// @desc: a register that the asynchronous reset of its block leaves out is reported, as the reset disables it; memories, registers with an initial value, and those in other blocks or with a synchronous reset are not
// @lrm: VLX-DATAFLOW, 9.4.2
// @top: top
// @expect: warning
// @diag: W-RESET-HOLD
module fifo (
  input  logic clk, rst_n, push, pop, input logic [7:0] d, output logic [7:0] q
);
  logic [7:0] mem [4];
  logic [1:0] head, tail;
  logic [7:0] pushed = 0;
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) head <= '0;
    else begin
      if (push) begin
        mem[head] <= d;
        head <= head + 1'b1;
        pushed <= pushed + 1'b1;
      end
      if (pop) tail <= tail + 1'b1;
    end
  always_ff @(posedge clk) q <= mem[tail] ^ pushed;
endmodule
module top (
  input logic clk, rst_n, push, pop, input logic [7:0] d, output logic [7:0] q, r, s
);
  fifo a (.*);
  fifo b (.q(r), .*);
  logic valid;
  always_ff @(posedge clk)
    if (!rst_n) valid <= 1'b0;
    else begin
      valid <= push;
      s <= valid ? d : s;
    end
endmodule
