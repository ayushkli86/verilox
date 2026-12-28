// @test: codegen
// @desc: elaborated output joins the ports of a header with the declared ports they stand for
// @lrm: VLX-EMIT, 23.2.2.1
// @top: top
module leaf({a, b}, .c(d[3:0]), d[7:4], e, y, , .r(s), {o1, o2[1]}, o2[0]);
 parameter W = 2; input [W-1:0] a; input b; input [7:0] d; input e; output y; output [2:0] s; output o1; output [1:0] o2;
 assign y = ^a ^ b & ^d ^ e; assign s = 3'({a, b}); assign o1 = d[7]; assign o2 = d[1:0]; endmodule
module top(input [2:0] p, input [3:0] q, r, input t, output y1, y2, output [2:0] s1, s2, output [1:0] o1, output o2);
 leaf u(p, q, r, t, y1, , s1, o1, o2); leaf #(3) v({p, t}, q, r, t, y2, , s2[2:0]); endmodule
