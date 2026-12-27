// @test: codegen
// @desc: a signal named from the top is the same one in every instance, also below the one that holds it
// @lrm: VLX-RTLIL, 23.6, 23.8
// @top: top
module leaf (input logic i, output logic x, y);
  assign x = top.m1.k ^ i;
  inv u ({top.n ^ x}, y);
endmodule

module inv (input logic i, output logic o);
  assign o = ~i;
endmodule

module mid (input logic a, output logic x, y);
  logic k;
  assign k = ~a;
  leaf l (k, x, y);
endmodule

module top (input logic [1:0] a, output logic [1:0] x, y);
  logic n;
  assign n = ^a;
  mid m1 (a[0], x[0], y[0]);
  mid m2 (a[1], x[1], y[1]);
endmodule
