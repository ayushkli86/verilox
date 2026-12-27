// @test: dataflow
// @desc: modules that always drive one net through their inout ports are reported at the net
// @expect: warning
// @lrm: VLX-DATAFLOW, 23.3
// @diag: W-MULTI-DRIVER
// @diag: W-COMB-LOOP
// @top: top
module drive (inout wire p, input logic d);
  assign p = d;
endmodule

module float (inout tri p, output tri o, input logic d, en);
  assign p = en ? d : 1'bz;
  assign o = en ? d : 1'bz;
endmodule

module top (input logic a, b, e, f, output logic x, y);
  wire w, v, u, loop;
  drive c1 (w, a);
  drive c2 (w, b);
  float f1 (v, u, a, e);
  float f2 (v, u, b, f);
  drive c3 (loop, ~loop);
  assign x = w, y = v ^ u;
endmodule
