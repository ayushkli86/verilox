// @test: codegen
// @desc: registers and logic above that write a signal of an instance under a condition drive an input of its module
// @lrm: VLX-RTLIL, 23.6, 12.4
// @top: top
module leaf (input logic a, output logic o, p, output logic [3:0] q);
  logic x, y;
  logic [3:0] v;
  assign o = x ^ a;
  assign p = y & a;
  assign q = v;
endmodule

module mid (input logic a, output logic o, p, output logic [3:0] q);
  leaf l (.*);
endmodule

module top (input logic clk, a, b, c, input logic [1:0] i, output logic o, p, output logic [3:0] q);
  mid u (.*);
  always_ff @(posedge clk)
    if (c) u.l.x <= b;
  always_comb begin
    u.l.y = 1'b0;
    if (c) u.l.y = b;
  end
  always_ff @(posedge clk)
    case (i)
      2'd0: u.l.v <= 4'd3;
      2'd1: u.l.v[i] <= b;
      default: ;
    endcase
endmodule
