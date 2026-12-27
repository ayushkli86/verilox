// @test: dataflow
// @desc: each element of an array of undefined cells drives its part of a connection
// @lrm: VLX-DATAFLOW, VLX-NETLIST, 23.3
// @blackbox
// @top: top
module top (input [3:0] a, input en, output [3:0] y, output [1:0] p, q);
  wire [1:0] n;
  BUF_X1 u [3:0] (.A(a), .Z(y));
  PAD v [0:1] (.I(a[1:0]), .OE(en), .Y({n[0], n[1]})), w [1:0] (.I(a[3:2]), .OE(en), .Y(p));
  assign q = n;
endmodule
