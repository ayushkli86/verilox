// @test: dataflow
// @desc: port expressions over inout ports, or over ports of different directions, are one net with them
// @lrm: VLX-DATAFLOW, 23.2.2.1, 23.3.3.7
// @top: top
module pad (inout wire p, input logic oe, d, output logic i);
  assign p = oe ? d : 1'bz;
  assign i = p;
endmodule
module pads (.p({a, b[2:1]}), .q({c, d}), .r(w), oe, dat, seen);
  inout a;
  inout [3:0] b;
  input c;
  output d;
  inout [1:0] w;
  input oe;
  input [3:0] dat;
  output [6:0] seen;
  assign a = oe ? dat[0] : 1'bz;
  assign b[1] = oe ? dat[1] : 1'bz;
  pad u0 (.p(b[2]), .oe(oe), .d(dat[2]), .i(seen[0]));
  assign d = c ^ dat[3];
  assign w[0] = oe ? dat[1] : 1'bz;
  assign seen[6:1] = {a, b[1], b[2], c, w};
endmodule
module top (input logic s, input logic [3:0] a, inout wire [1:0] r, output logic [6:0] y, output wire [2:0] z);
  wire [2:0] p;
  pads u (.p(p), .q({a[1], z[0]}), .r(r), .oe(s), .dat(a), .seen(y));
  assign p = s ? 3'bz : a[2:0];
  assign z[2:1] = p[2:1];
endmodule
