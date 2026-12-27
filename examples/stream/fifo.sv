// fifo.sv
module fifo #(parameter int DEPTH = 4) (
  input  logic            clk,
  input  logic            rst_n,
  input  logic            push,
  input  word_pkg::word_t in,
  output logic            full,
  input  logic            pop,
  output word_pkg::word_t out,
  output logic            empty
);
  localparam int W = $clog2(DEPTH);
  word_pkg::word_t mem [DEPTH];
  logic [W:0] wr, rd;

  assign empty = wr == rd;
  assign full  = wr == {~rd[W], rd[W-1:0]};
  assign out   = mem[rd[W-1:0]];

  always_ff @(posedge clk)
    if (push && !full) mem[wr[W-1:0]] <= in;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      wr <= '0;
      rd <= '0;
    end else begin
      if (push && !full) wr <= wr + 1'b1;
      if (pop && !empty) rd <= rd + 1'b1;
    end
endmodule
