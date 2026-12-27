// @test: codegen
// @desc: patterns that differ in their ? bits, 1 and 1.0, and two types of one name each give a module of their own
// @lrm: VLX-RTLIL, 23.10, 6.20.2, 6.20.3, 12.5.1
// @top: top
module hit #(parameter [7:0] PAT = 8'h00) (input logic [7:0] c, output logic y);
  always_comb
    casez (c)
      PAT: y = 1'b1;
      default: y = 1'b0;
    endcase
endmodule

module half #(parameter P = 0) (output logic [7:0] y);
  localparam int X = P / 2 * 10;
  assign y = X;
endmodule

module size #(parameter type T = logic) (output logic [7:0] y);
  assign y = $bits(T);
endmodule

module word #(parameter int W = 4) (output logic [7:0] y);
  typedef logic [W-1:0] word_t;
  size #(.T(word_t)) u (.y);
endmodule

module top (input logic [7:0] c, output logic h0, h1, output logic [7:0] r0, r1, s0, s1);
  hit #(.PAT(8'b0000_1?0?)) u_h0 (.c, .y(h0));
  hit #(.PAT(8'b0000_0?1?)) u_h1 (.c, .y(h1));
  half #(1) u_r0 (.y(r0));
  half #(1.0) u_r1 (.y(r1));
  word #(4) u_s0 (.y(s0));
  word #(6) u_s1 (.y(s1));
endmodule
