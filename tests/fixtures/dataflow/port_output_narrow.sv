// @test: dataflow
// @desc: signals above the bits of an output port that is narrower than its connection are 0, or its sign
// @expect: warning
// @lrm: VLX-DATAFLOW, 23.3
// @diag: W-PORT-WIDTH
// @top: top
module inv (input logic [3:0] i, output logic [3:0] o, output logic signed [3:0] s);
  assign o = ~i;
  assign s = ~i;
endmodule

module top (input logic [3:0] i, output logic [3:0] a, b, output logic [2:0] c, output logic [4:0] d);
  inv u (.i, .o({a, b}), .s({c, d}));
endmodule
