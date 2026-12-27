// blink.sv
module blink (input logic clk, rst_n, start, output logic led);
  typedef enum logic {IDLE, RUN} state_t;
  state_t     state;
  logic [2:0] count;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      state <= IDLE;
      count <= '0;
    end else if (state == IDLE) begin
      if (start) state <= RUN;
    end else begin
      count <= count + 1'b1;
      if (count == 7) state <= IDLE;
    end

  assign led = (state == RUN);
endmodule
