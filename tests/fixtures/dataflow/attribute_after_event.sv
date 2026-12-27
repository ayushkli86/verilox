// @test: dataflow
// @desc: the statement of an always block is found behind attributes that follow its event control
// @lrm: VLX-DATAFLOW, 5.12, 9.4.2
// @top: top
module top (input logic clk, s, a, b, output logic x, y);
  always @* (* full_case, parallel_case *) case (s)
    1'b0: x = a;
    1'b1: x = b;
  endcase
  always @(posedge clk) (* mark *) if (s) y <= a;
endmodule
