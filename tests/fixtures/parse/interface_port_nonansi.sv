// @test: parse
// @desc: interface ports declared in the body, with and without a modport
// @lrm: 25.3, 25.5, 23.2.2
interface bus #(parameter W = 4);
  wire [W-1:0] d;
  modport sink (input d);
endinterface

module read (b, y);
  bus.sink b;
  output [b.W-1:0] y;
  assign y = b.d;
endmodule

module drive (y, b);
  input [5:0] y;
  bus b [1:0];
  assign b[1].d = y, b[0].d = ~y;
endmodule

module top (input [5:0] x, output [5:0] y, z);
  bus #(6) i [1:0] ();
  drive d (x, i);
  read u0 (.b(i[1]), .y(y));
  read u1 (.b(i[0].sink), .y(z));
endmodule
