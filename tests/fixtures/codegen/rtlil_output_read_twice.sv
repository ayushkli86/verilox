// @test: codegen
// @desc: an output port that is connected and also read by name has one connection
// @lrm: VLX-RTLIL, 23.3.3, 23.6
// @top: top
module leaf (input logic [1:0] i, output logic [1:0] o);
  assign o = ~i;
endmodule

module middle (input logic [1:0] i, output logic [1:0] o, z);
  leaf u (.i(i), .o(o));
  assign z = u.o;
endmodule

module top (input logic [3:0] a, output logic [3:0] y, output logic [1:0] z, w, v);
  leaf u [1:0] (.i(a), .o(y));
  assign z = u[1].o;
  middle m (.i(a[1:0]), .o(w), .z());
  assign v = m.u.o ^ m.o;
endmodule
