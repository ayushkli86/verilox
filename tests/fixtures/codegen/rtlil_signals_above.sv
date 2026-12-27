// @test: codegen
// @desc: rtlil of a module that reads a signal of the instance above it, or of one beside it, in modules that are used several times
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: VLX-RTLIL, 23.8, 23.10.1
// @top: top
module peer (input logic [3:0] a);
  wire [3:0] v;
  assign v = ~a;
endmodule

module leaf #(parameter int P = 1) (input logic [3:0] a, output logic [3:0] y);
  assign y = a ^ mid.s ^ beside.v ^ P[3:0];
endmodule

module mid (input logic [3:0] a, output logic [3:0] y);
  wire [3:0] s, r;
  assign s = a + 4'd1;
  leaf u (.a(a), .y(r));
  leaf v (.a(r), .y(y));
endmodule

module near (input logic [3:0] a, output logic [3:0] y);
  mid m (.a(a), .y(y));
  peer beside (.a(a));
endmodule

module top (input logic [3:0] a, output logic [3:0] w, x, y, z);
  mid m0 (.a(a), .y(w));
  mid m1 (.a(a), .y(x));
  near n0 (.a(a), .y(y));
  near n1 (.a(a), .y(z));
  peer beside (.a(a + 4'd2));
  defparam m0.v.P = 7;
endmodule
