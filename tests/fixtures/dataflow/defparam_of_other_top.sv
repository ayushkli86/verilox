// @test: dataflow
// @desc: a module that only holds defparams for another top module, which verilox does not follow, is reported
// @expect: warning
// @diag: W-DEFPARAM
// @diag: W-UNFOLLOWED
// @lrm: VLX-DATAFLOW, 23.10.1
// @top: auto
module leaf #(parameter logic [3:0] V = 1) (output logic [3:0] y);
  assign y = V;
endmodule

module design_top (output logic [3:0] y);
  leaf u (.y);
endmodule

module settings;
  defparam design_top.u.V = 5;
endmodule
