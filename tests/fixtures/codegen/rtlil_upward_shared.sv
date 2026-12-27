// @test: codegen
// @desc: instances of one module share an RTLIL module when a name found above means the same place in each, and have their own when it does not
// @lrm: VLX-RTLIL, 23.6, 23.8
// @top: top
module near (output logic y);
  assign y = mid.k;
endmodule

module far (output logic y);
  assign y = top.m1.k;
endmodule

module mid (input logic a, output logic y, z);
  logic k;
  assign k = ~a;
  near n (.y(y));
  far f (.y(z));
endmodule

module top (input logic a, b, output logic [1:0] y, z);
  mid m1 (.a(a), .y(y[0]), .z(z[0]));
  mid m2 (.a(b), .y(y[1]), .z(z[1]));
endmodule
