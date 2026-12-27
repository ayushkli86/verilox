// @test: codegen
// @desc: a signal inside one instance that a later instance reads, by name and in a connection, is connected at both
// @lrm: VLX-RTLIL, 23.3.3, 23.6
// @top: top
module source (input logic a, output logic y);
  logic k, m;
  assign k = ~a;
  assign m = k ^ y;
  assign y = a;
endmodule

module sink (input logic d, output logic y);
  assign y = d;
endmodule

module reader (output logic y);
  assign y = top.s.m;
endmodule

module top (input logic a, output logic x, y, z);
  source s (.a(a), .y(x));
  sink t (.d(s.k), .y(y));
  reader r (.y(z));
endmodule
