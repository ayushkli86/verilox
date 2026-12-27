// @test: dataflow
// @desc: string and real parameters in run-time code: a case and an if they decide, characters, a method, a rounded value, and arrays of parameters declared in a block
// @lrm: VLX-DATAFLOW, 5.9, 11.3, 12.5, 6.20
// @top: top
module top #(parameter string MODE = "fast", parameter KIND = "fifo", parameter real R = 2.5)
            (input logic [7:0] a, input logic s,
             output logic [7:0] y1, y2, y3, y4, y5, y6, output logic [31:0] y7);
  always_comb
    case (MODE)
      "slow": y1 = a;
      "fast": y1 = ~a;
      default: y1 = 8'd0;
    endcase
  always_comb
    case (KIND)
      "ram": y2 = a;
      "fifo": y2 = ~a;
      default: y2 = 8'd0;
    endcase
  assign y3 = R > 2.0 ? a : 8'd0;
  assign y4 = R * 3;
  always_comb y5 = {MODE[0]} ^ a;
  always_comb begin
    localparam logic [7:0] STEP [2] = '{8'd3, 8'd4};
    y6 = s ? STEP[1] + MODE.len() : STEP[0];
  end
  assign y7 = "a\nb";
endmodule
