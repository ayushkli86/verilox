// @test: codegen
// @desc: the statements after an if or case read what a recursive task call in it assigned
// @lrm: VLX-RTLIL, 13.5, 13.4.2
// @top: top
module top (input logic [1:0] a, output logic [3:0] y);
  task automatic t(input logic [1:0] n, output logic [3:0] r);
    r = 4'd1;
    if (n != 0) begin
      if (a[0]) t(n - 2'd1, r);
      case (a[1])
        1'b1: t(n >> 1, r);
        default: r = r + 4'd2;
      endcase
      r = r + 4'd4;
    end
  endtask
  always_comb t(2'd2, y);
endmodule
