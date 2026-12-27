// @test: elab
// @desc: constants that the bound interface does not declare, in a range and in a localparam; W is found
// @lrm: 25.3
// @top: top
// @expect: error
// @diag: E-UNDECLARED
interface bus #(parameter int W = 8);
  logic [W-1:0] d;
endinterface

module user (bus b, output int q);
  logic [b.WIDTH-1:0] x;
  localparam int N = b.DEPTH + b.W;
  assign x = '0, q = N;
endmodule

module top (output int q);
  bus i ();
  user u (.b(i), .q(q));
endmodule
