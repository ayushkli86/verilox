// @test: dataflow
// @desc: constants of the bound interface in expressions: an enum value, a member of a structure, a table at a run-time index, a string and a real
// @lrm: VLX-DATAFLOW, 25.3, 25.5
// @top: top
interface bus #(parameter int W = 8) (input logic [1:0] x);
  typedef enum logic [1:0] {IDLE, BUSY = 2} state_t;
  localparam int TABLE [2] = '{3, 4};
  localparam string NAME = "ab";
  localparam real RATIO = 2.5;
  state_t state;
  assign state = state_t'(x);
  modport slave (input state);
endinterface

module user (bus.slave b, input logic k, output logic busy, output int t, r, s);
  localparam real TWICE = b.RATIO * 2;
  assign busy = b.state == b.BUSY;
  assign t = b.TABLE[k];
  assign r = int'(TWICE);
  assign s = b.NAME == "ab" ? b.W : 0;
endmodule

module top (input logic [1:0] x, input logic k, output logic busy, output int t, r, s);
  bus i (.x);
  user u (.b(i), .*);
endmodule
