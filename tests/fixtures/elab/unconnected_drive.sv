// @test: elab
// @desc: input ports left open have the value that a directive before the module gives them
// @lrm: 22.9, 22.3
// @top: top
`unconnected_drive pull1
module leaf(input a, input [3:0] b, output y, output [3:0] z, input c, output w); assign y = a; assign z = b; assign w = c; endmodule
`unconnected_drive pull0
module low(input a, output y); assign y = a; endmodule
`resetall
module plain(input a, output y); assign y = a; endmodule
module top(input p, output [9:0] y1, output [3:0] z1, z2, z3); wire [3:0] n;
 leaf u(.a(), .y(y1[0]), .z(z1), .w(y1[1])); leaf v(p, , y1[2], z2, , y1[3]); leaf x(p, 4'd5, y1[4], z3);
 leaf w0(.b(4'd3), .y(y1[5]), .c(p), .w(y1[6])); low l(.y(y1[7])); low m(, y1[8]); plain q(.a(p), .y(y1[9])); endmodule
