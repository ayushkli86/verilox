// crossing.sv
module crossing (
  input  logic       clk_a, clk_b, rst_n, test_mode,
  input  logic       start,
  input  logic [3:0] value,
  output logic [3:0] total,
  output logic       busy
);
  logic       request, meta, go, clear, rst_b_n;
  logic [3:0] held;

  always_ff @(posedge clk_a or negedge rst_n)
    if (!rst_n) request <= 1'b0;
    else request <= start;

  always_ff @(posedge clk_a)
    if (start) held <= value;

  always_ff @(posedge clk_b or negedge rst_n)
    if (!rst_n) {go, meta} <= '0;
    else {go, meta} <= {meta, request};

  always_ff @(posedge clk_b or negedge rst_b_n)
    if (!rst_b_n) total <= '0;
    else if (go) total <= total + held;

  always_ff @(posedge clk_b or negedge rst_n)
    if (!rst_n) clear <= 1'b0;
    else clear <= (total == 4'd15);

  always_ff @(posedge clk_b) busy <= request | go;

  assign rst_b_n = rst_n & (test_mode | ~clear);
endmodule
