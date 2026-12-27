// @test: dataflow
// @desc: the next state from a function is followed, so the state machine and its conditions are found
// @lrm: VLX-DATAFLOW, 13.4, 13.4.1
// @top: top
// @expect: ok
module top (input logic clk, rst, go, stop, output logic busy);
  typedef enum logic [1:0] {IDLE, RUN, DONE} state_t;
  state_t state;
  function automatic state_t next(input state_t now, input logic start, finish);
    case (now)
      IDLE: return start ? RUN : IDLE;
      RUN: return finish ? DONE : RUN;
      default: return IDLE;
    endcase
  endfunction
  always_ff @(posedge clk)
    if (rst) state <= IDLE;
    else state <= next(state, go, stop);
  assign busy = state == RUN;
endmodule
