// timer.sv
module timer (
  input  logic       clk,
  input  logic       rst_n,
  input  logic       start,
  input  logic [7:0] ticks,
  output logic       busy,
  output logic       done
);
  logic [5:0] left;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) left <= '0;
    else if (start) left <= ticks;
    else if (left != 0) left <= left - 1'b1;

  always_comb begin
    if (left != 0) busy = 1'b1;
    done = (left == 1);
  end
endmodule
