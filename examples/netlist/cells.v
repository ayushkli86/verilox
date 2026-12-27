// cells.v
module INV (input A, output Y);
  assign Y = ~A;
endmodule

module NAND2 (input A, B, output Y);
  assign Y = ~(A & B);
endmodule

module XOR2 (input A, B, output Y);
  assign Y = A ^ B;
endmodule

module DFF (input CK, D, output reg Q);
  always @(posedge CK) Q <= D;
endmodule
