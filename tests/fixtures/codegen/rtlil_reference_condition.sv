// @test: codegen
// @desc: a signal of an instance below that a branch of an if or a case assigns gets its value
// @lrm: VLX-RTLIL, 23.6, 12.4, 12.5
// @top: top
module holder (output logic [3:0] y);
  logic [1:0] q, c;
  assign y = {q, c};
endmodule

module top (input logic clk, en, input logic [1:0] s, d, output logic [3:0] y);
  holder u (.y(y));
  always_ff @(posedge clk) if (en) u.q <= d;
  always_comb
    case (s)
      2'd0: u.c = d;
      2'd1: u.c = ~d;
      default: u.c = 2'b10;
    endcase
endmodule
