// status.sv
module mask_irq (input logic [3:0] irq, mask, output logic [3:0] active);
  assign active = irq & ~mask;
endmodule

module status (
  input  logic       clk, rst_n, clear, test_mode,
  input  logic [3:0] irq, mask,
  output logic [3:0] flags,
  output logic       alarm
);
  logic [3:0] active, next;

  mask_irq u_mask (.irq, .mask, .active);

  always_comb begin
    next = flags | active;
    if (clear) next = active;
    if (test_mode) next[3] = 1'b1;
  end

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) flags <= '0;
    else flags <= next;

  assign alarm = |flags[3:2];
endmodule
