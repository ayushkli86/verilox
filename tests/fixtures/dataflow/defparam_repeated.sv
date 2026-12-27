// @test: dataflow
// @desc: of several defparams of one parameter the last in the source counts, also when another module writes it
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: VLX-DATAFLOW, 23.10.1
// @top: top
module leaf #(parameter logic [3:0] V = 1) (output logic [3:0] y);
  assign y = V;
endmodule

module mid (output logic [3:0] y);
  leaf u (.y);
  defparam u.V = 2;
endmodule

module top (output logic [3:0] a, b);
  leaf u (.y(a));
  mid m (.y(b));
  defparam u.V = 3;
  defparam u.V = 4;
  defparam m.u.V = 5;
endmodule
