// @test: elab
// @desc: of min:typ:max values a parameter takes the typical one
// @lrm: 6.20, 11.6.1
// @top: top
module top #(parameter int A = 1:2:3) ();
  localparam B = (4:5:6) + A;
  localparam real R = 0.5:1.5:2.5;
  localparam logic [7:0] W = 8'd1 : 8'd9 : 8'd3;
  logic [A-1:0] q;
endmodule
