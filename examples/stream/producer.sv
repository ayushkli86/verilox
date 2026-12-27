// producer.sv
module producer (
  input  logic            clk,
  input  logic            rst_n,
  input  logic            ready,
  output logic            valid,
  output word_pkg::word_t word
);
  logic [7:0] count;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) count <= '0;
    else if (ready) count <= count + 1'b1;  // count the words that were taken

  assign valid = 1'b1;
  assign word  = '{last: &count[1:0], data: count};
endmodule
