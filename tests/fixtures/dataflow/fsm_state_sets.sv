// @test: dataflow
// @desc: state machines whose conditions hold for a set of states: single bits of a one-hot state, a relational operator, case inside with a range, and a signal that tests the state
// @lrm: VLX-DATAFLOW, 11.4.4, 11.4.13, 12.5.2, 12.5.4
// @top: top
module top (
  input  logic clk, rst_n, go, stop,
  output logic [2:0] hot, near,
  output logic [1:0] low
);
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) hot <= 3'b001;
    else case (1'b1)
      hot[0]: if (go) hot <= 3'b010;
      hot[1]: hot <= stop ? 3'b001 : 3'b100;
      default: hot <= 3'b001;
    endcase

  logic [1:0] next;
  wire idle = low == 0;
  always_comb begin
    next = low;
    if (idle) begin if (go) next = 1; end
    else if (low >= 2) next = 0;
    else next = stop ? 0 : 2;
  end
  always_ff @(posedge clk or negedge rst_n) low <= !rst_n ? 0 : next;

  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) near <= 0;
    else case (near) inside
      0: if (go) near <= 1;
      [1:2]: near <= stop ? 0 : 5;
      3'b1?1: near <= 0;
    endcase
endmodule
