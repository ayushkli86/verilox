// @test: dataflow
// @desc: S of a mux is an input and S of an adder an output; nets of a cell without a known output are not undriven
// @lrm: VLX-DATAFLOW, VLX-NETLIST
// @blackbox
// @top: top
module top (input clk, a, b, s, input [3:0] addr, output y, m, sum, carry, output [7:0] q);
  wire n, t;
  wire [3:0] row;
  wire [7:0] w;
  INV_X1 u0 (.A(s), .ZN(n));
  MUX2_X1 u1 (.A(a), .B(b), .S(n), .Z(y));
  sky130_fd_sc_hd__mux4_1 u2 (.A0(a), .A1(b), .A2(a), .A3(b), .S0(s), .S1(n), .X(m));
  FA_X1 u3 (.A(a), .B(b), .CI(s), .CO(carry), .S(t));
  assign sum = t;
  assign row = ~addr;
  sram u4 (.clk(clk), .row(row), .bits(w));
  assign q = w;
endmodule
