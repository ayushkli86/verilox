// counter_fixed.v
module counter (clk, en, q);
  input clk, en;
  output [1:0] q;
  wire n1, n2, n3, n4, n5, clk2;

  XOR2  u1 (.A(q[0]), .B(en), .Y(n1));
  NAND2 u2 (.A(q[0]), .B(en), .Y(n2));
  INV   u3 (.A(n2), .Y(n3));
  XOR2  u4 (.A(q[1]), .B(n3), .Y(n4));
  INV   c1 (.A(clk), .Y(n5));
  INV   c2 (.A(n5), .Y(clk2));
  DFF   r0 (.CK(clk), .D(n1), .Q(q[0]));
  DFF   r1 (.CK(clk2), .D(n4), .Q(q[1]));
endmodule
