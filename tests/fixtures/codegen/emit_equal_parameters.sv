// @test: codegen
// @desc: instances with equal parameters are written as one module only when a defparam, a name above and the interface behind a port do not make them differ
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: VLX-EMIT, 23.10.1, 23.8, 25.3
// @top: top
interface bus #(parameter int W = 8);
  logic [W-1:0] d;
endinterface

module fill (bus b);
  if ($bits(b.d) > 8) assign b.d = '1;
  else assign b.d = '0;
endmodule

module leaf #(parameter int V = 1) (output logic [7:0] y);
  assign y = V;
endmodule

module mid (output logic [7:0] y);
  leaf u (.y);
endmodule

module top (output logic [7:0] y0, y1, y2, d0, d1, output logic [15:0] d2);
  mid m0 (.y(y0));
  mid m1 (.y(y1));
  mid m2 (.y(y2));
  defparam m1.u.V = 5;
  bus b0 ();
  bus b1 ();
  bus #(16) b2 ();
  fill f0 (.b(b0));
  fill f1 (.b(b1));
  fill f2 (.b(b2));
  assign d0 = b0.d, d1 = b1.d, d2 = b2.d;
endmodule
