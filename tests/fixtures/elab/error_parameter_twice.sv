// @test: elab
// @desc: a parameter or type has one declaration in a scope; another scope may use its name
// @lrm: 6.20, 6.18
// @top: top
// @expect: error
// @diag: E-REDECLARED
module top #(parameter int W = 4) (output logic [7:0] y);
  localparam int N = 4;
  localparam int N = 8;
  typedef logic [3:0] word_t;
  typedef logic [7:0] word_t;
  if (1) begin : g
    localparam int N = 2;
    typedef logic word_t;
    word_t x;
    assign x = N[0];
  end
  assign y = 8'(N + W);
endmodule
