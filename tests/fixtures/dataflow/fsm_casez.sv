// @test: dataflow
// @desc: a state machine whose case has wildcards in some labels
// @lrm: VLX-DATAFLOW, 12.5.1
// @top: top
module top (input logic clk, rst, go, stop, output logic busy);
  logic [1:0] s;
  always_ff @(posedge clk or posedge rst)
    if (rst) s <= 2'd0;
    else
      casez (s)
        2'd0: if (go) s <= 2'd1;
        2'd1: s <= 2'd2;
        2'b1?: if (stop) s <= 2'd0;
        default: s <= 2'd0;
      endcase
  assign busy = s != 2'd0;
endmodule
