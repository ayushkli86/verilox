// @test: dataflow
// @desc: an output of the top module without a driver is reported, a signal on a port that nothing reads is not
// @lrm: VLX-DATAFLOW, 23.2.2
// @top: top
// @expect: warning
// @diag: W-UNDRIVEN
module leaf (input logic a, unread, output logic y);
  assign y = a;
endmodule
module top (input logic a, output logic y, z);
  wire open;
  leaf u (.a, .unread(open), .y);
endmodule
