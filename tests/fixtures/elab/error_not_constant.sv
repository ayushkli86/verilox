// @test: elab
// @desc: a signal where a constant is needed is an error, once for each expression: parameters, dimensions, generate constructs, overrides, enum values, replication counts, select bounds, cast sizes and constant functions; operands of type queries and of a branch not taken are not
// @lrm: 11.3, 6.20, 13.4.3, 27.4, 27.5, 11.4.12.1, 11.5.1
// @top: top
// @expect: error
// @diag: E-NOT-CONST
module leaf #(parameter int P = 1) (input logic i);
endmodule
module top (input logic [7:0] a, input logic s, output logic [7:0] w, x, y, z);
  localparam int VALUE = a + a;
  logic [s:0] range;
  if (s) begin : g logic q; end
  case (a) 0: begin : h logic q; end endcase
  for (genvar i = 0; i < a; i++) begin : l logic q; end
  leaf #(.P(s)) u (.i(s));
  typedef enum logic [7:0] {A, B = a} e_t;
  assign w = {s{1'b1}};
  assign x = a[s:0];
  assign y = a[1 +: s];
  assign z = s'(a);
  function automatic int f(int n);
    return n + s;
  endfunction
  function automatic int g2(int n);
    return f(n) + f(n);
  endfunction
  localparam int CALL = g2(3);
  localparam int SIZE = $bits(a);
  localparam int TAKEN = SIZE == 8 ? 1 : a;
endmodule
