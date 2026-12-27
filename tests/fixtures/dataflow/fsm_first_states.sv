// @test: dataflow
// @desc: a state machine can start in the initial value of its register and in what a second asynchronous reset loads
// @lrm: VLX-DATAFLOW, 6.8
// @top: top
module top (input logic clk, rst, set, go, output logic [2:0] busy);
  logic [1:0] declared = 0, assigned, s;
  initial assigned = 3;
  always_ff @(posedge clk)
    case (declared)
      0: if (go) declared <= 1;
      1: declared <= 2;
      2: declared <= 1;
      default: ;
    endcase
  always @(posedge clk)
    case (assigned)
      3: if (go) assigned <= 1;
      1: assigned <= 2;
      default: assigned <= 1;
    endcase
  always_ff @(posedge clk or posedge rst or posedge set)
    if (rst) s <= 0;
    else if (set) s <= 3;
    else
      case (s)
        0: if (go) s <= 1;
        1, 3: s <= 0;
        default: ;
      endcase
  assign busy = {declared != 0, assigned != 0, s != 0};
endmodule
