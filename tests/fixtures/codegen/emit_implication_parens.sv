// @test: codegen
// @desc: a conditional operator beside -> or <-> is printed in parentheses, which some readers need although its precedence is higher
// @lrm: VLX-EMIT, 11.3.2, 11.4.7
module m (input logic a, b, c, d, output logic w, x, y, z);
  assign w = (a ? b : c) -> d;
  assign x = a ? b : c -> d;
  assign y = a ? b : (c -> d);
  assign z = a <-> (b ? c : d);
endmodule
