// @test: dataflow
// @desc: the next state is followed through a module of its own and several signals, and tests of the state decide which of many nested choices can be reached
// @lrm: VLX-DATAFLOW, 23.3.3, 12.5
// @top: top
module next_state (input logic [1:0] cur, input logic go, output logic [1:0] nx);
  always_comb begin
    nx = cur;
    case (cur)
      0: if (go) nx = 1;
      1: nx = 2;
      default: nx = 0;
    endcase
  end
endmodule
module top (input logic clk, rst, go, clr, back, output logic o);
  logic [1:0] state, nx, nq, s, n;
  next_state u_next (.cur(state), .go, .nx);
  assign nq = clr ? 2'd0 : nx;
  always_ff @(posedge clk or posedge rst) if (rst) state <= 0; else state <= nq;
  always_comb begin
    n = s;
    case (s) 0: if (go) n = 1; 1: n = 2; default: n = 0; endcase
    for (int i = 0; i < 20; i++) case (s) 2: if (back) n = 1; default: ; endcase
  end
  always_ff @(posedge clk or posedge rst) if (rst) s <= 0; else s <= n;
  assign o = state == 0 && s == 0;
endmodule
