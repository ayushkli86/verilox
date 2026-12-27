// top.sv
module top (
  input  logic       clk,
  input  logic       rst_n,
  input  logic       next,
  output logic [7:0] data,
  output logic       last,
  output logic       empty
);
  word_pkg::word_t in, out;
  logic valid, full;

  producer u_producer (.clk, .rst_n, .ready(!full), .valid, .word(in));

  fifo #(.DEPTH(8)) u_fifo (
    .clk, .rst_n, .push(valid), .in, .full, .pop(next), .out, .empty
  );

  assign data = out.data;
  assign last = out.last;
endmodule
