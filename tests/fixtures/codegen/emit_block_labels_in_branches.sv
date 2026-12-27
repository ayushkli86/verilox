// @test: codegen
// @desc: elaborated output keeps apart the blocks and labels that a generate loop repeats, also under if and case, with their end labels and disable
// @lrm: VLX-EMIT, 9.3.4, 9.6.2, 23.9, 27.4
// @top: top
module top (input logic clk, rst, input logic [1:0] a, b, output logic [1:0] y, z);
  for (genvar i = 0; i < 2; i++) begin : g
    always @(posedge clk)
      if (rst) begin : clr
        y[i] <= 0;
      end : clr
      else
        case (a[i])
          1'b1: begin : run
            if (b[i]) disable run;
            y[i] <= b[1-i];
          end
          default: y[i] <= b[i];
        endcase
    always_comb begin
      z[i] = 0;
      find: for (int k = 0; k < 2; k++) if (a[k]) disable find; else z[i] = b[k];
    end
  end
endmodule
