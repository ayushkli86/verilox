// @test: dataflow
// @desc: wired nets have several drivers without a warning, any other net does not
// @expect: warning
// @lrm: VLX-DATAFLOW, 6.6
// @diag: W-MULTI-DRIVER
// @top: top
module drive (input logic a, output wire y);
  assign y = a;
endmodule

module top (input logic a, b, output wor o, output wire p, q, r);
  wand w;
  trior t;
  wire n;
  assign o = a;
  assign o = b;
  assign w = a, w = b;
  drive d (a, t);
  drive e (b, t);
  assign n = a;
  assign n = b;
  assign p = w, q = t, r = n;
endmodule
