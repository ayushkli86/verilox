// @test: codegen
// @desc: pins of undefined modules by position and of an array whose wide pins only Yosys can split
// @lrm: VLX-RTLIL, VLX-NETLIST, 23.3
// @blackbox
// @top: top
module top (input logic A, b, input logic [1:0] w, output logic Y, z, output logic [1:0] o, p);
  CELL u (A, b, z);
  NAND2 n (.A(A), .B(b), .Y(Y));
  PAD c [1:0] (.a(w), .en(b), .o(o));
  INV i [1:0] (.a(b), .o());
  assign p = w;
endmodule
