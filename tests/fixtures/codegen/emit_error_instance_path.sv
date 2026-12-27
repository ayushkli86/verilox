// @test: codegen
// @desc: elaborated output reports an instance in a generate block whose path is the escaped name of a signal
// @expect: error
// @diag: E-EMIT-UNSUPPORTED
// @lrm: VLX-EMIT, 5.6.1, 27.6
// @top: top
module inv (input logic a, output logic o);
  assign o = ~a;
endmodule

module top (input logic a, output logic y, z);
  wire \g.i = a;
  if (1) begin : g
    inv i (a, z);
  end
  assign y = \g.i ;
endmodule
