// @test: dataflow
// @desc: an x or z in a label of a plain case matches no signal, and wildcards of a constant casez selector match every value
// @lrm: 12.5, 12.5.1
// @top: top
// @expect: warning
// @diag: W-CASE-NEVER
module top #(parameter logic [1:0] S = 2'b10) (
  input logic [1:0] s, input logic [3:0] a, output logic x, y, z
);
  always_comb case (s) 2'b1?: x = a[0]; default: x = a[1]; endcase
  always_comb case (S) 2'b1?: y = a[0]; default: y = a[1]; endcase
  always_comb casez (4'b1??0) a: z = 1'b1; default: z = 1'b0; endcase
endmodule
