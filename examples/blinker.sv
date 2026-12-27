// blinker.sv
module sync2 (input logic clk, input logic d, output logic q);
  logic meta;
  always_ff @(posedge clk) begin
    meta <= d;
    q    <= meta;
  end
endmodule

module blinker #(parameter int LIMIT = 9) (
  input  logic clk,
  input  logic rst_n,
  input  logic button,
  output logic led,
  output logic error
);
  typedef enum logic [1:0] {OFF, WAIT, ON} state_t;
  state_t state, next;
  logic [$clog2(LIMIT + 1)-1:0] count;
  logic pressed;

  sync2 u_sync (.clk, .d(button), .q(pressed));

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      state <= OFF;
      count <= '0;
    end else begin
      state <= next;
      count <= (state == WAIT) ? count + 1'b1 : '0;
    end

  always_comb
    case (state)
      OFF:     next = pressed ? WAIT : OFF;
      WAIT:    next = count == LIMIT ? ON : WAIT;
      ON:      next = pressed ? ON : OFF;
      default: next = OFF;
    endcase

  always_comb begin
    led = (state == ON);
    if (state == WAIT && !pressed) error = 1'b1;
  end
endmodule
