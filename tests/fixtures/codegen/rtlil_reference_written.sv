// @test: codegen
// @desc: signals of other instances that are written in part, or read by two modules above, have one driver for each bit
// @lrm: VLX-RTLIL, 23.6, 23.8
// @top: top
module leaf (input logic a, output logic both);
  logic [2:0] k;
  assign k[0] = ~a;
  assign both = &k;
endmodule

module reader (input logic a, output logic y, both);
  leaf u (.a(a), .both(both));
  assign y = ^u.k;
endmodule

module writer (input logic a);
  assign top.r.u.k[1] = a;
  assign top.w[0] = a;
endmodule

module top (input logic a, b, output logic y, both, output logic [1:0] w, output logic [2:0] k);
  reader r (.a(a), .y(y), .both(both));
  writer s (.a(b));
  assign r.u.k[2] = a ^ b;
  assign w[1] = ~b;
  assign k = r.u.k;
endmodule
