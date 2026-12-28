// @test: dataflow
// @desc: tran gates join nets: chains, arrays, pads and a module that joins two nets outside
// @lrm: VLX-DATAFLOW, 28.8, 23.3.3.7
// @top: top
module switch (inout wire p, q);
  tran (p, q);
endmodule
module pad (inout wire p, input logic oe, d, output logic i);
  assign p = oe ? d : 1'bz;
  assign i = p;
endmodule
module top (input logic [3:0] a, input logic s, output wire y0, y1, output wire [2:0] y2,
            output logic y3, y4);
  wire n1, n2, m1, m2, m3, c1, c2;
  tran (y0, n2);
  tran (n1, n2);
  assign n1 = a[0] ^ s;
  switch u1 (.p(m1), .q(m2));
  switch u2 (.q(m2), .p(m3));
  assign m3 = a[1];
  assign y1 = m1;
  wire [2:0] v = a[2:0] + 1;
  tran g [2:0] (y2, v);
  tran (c1, c2);
  pad p1 (.p(c1), .oe(s), .d(a[2]), .i(y3));
  pad p2 (.p(c2), .oe(~s), .d(a[3]), .i(y4));
endmodule
