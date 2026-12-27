// @test: codegen
// @desc: a module whose instances mean different signals by one name is written once for each
// @lrm: VLX-RTLIL, 23.6
// @top: top
module leaf (output logic x);
  assign x = top.m1.k & top.m2.k;
endmodule

module mid (input logic a, output logic x);
  logic k;
  assign k = ~a;
  leaf l (x);
endmodule

module top (input logic [1:0] a, output logic [1:0] x);
  mid m1 (a[0], x[0]);
  mid m2 (a[1], x[1]);
endmodule
