// @test: dataflow
// @desc: each element of a packed array of states is a state machine when the whole array is loaded at once
// @lrm: VLX-DATAFLOW, 7.4.1, 6.19
// @top: top
module top (input logic clk, rst_n, input logic [1:0] go, stop, output logic [1:0] busy, on);
  typedef enum logic [1:0] {IDLE, RUN, DONE} state_t;
  state_t [1:0] q, d;
  logic [1:0][1:0] n;
  always_comb begin
    d = q;
    for (int i = 0; i < 2; i++)
      case (q[i])
        IDLE: if (go[i]) d[i] = RUN;
        RUN: if (stop[i]) d[i] = DONE;
        default: d[i] = IDLE;
      endcase
  end
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) begin
      q <= '0;
      n <= '0;
    end else begin
      q <= d;
      n <= {n[1] == 0 ? 2'd2 : 2'd0, n[0]};
    end
  assign busy = {q[1] != IDLE, q[0] != IDLE};
  assign on = {n[1] == 2, n[0] == 2};
endmodule
