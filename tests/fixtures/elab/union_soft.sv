// @test: elab
// @desc: the members of a soft packed union can have different widths
// @lrm: 7.3.1
// @top: top
module top (input logic [7:0] a, output logic [15:0] y, output logic [7:0] z);
  typedef union soft packed {
    logic [15:0] all;
    logic [7:0] low;
  } both;
  both u;
  assign u.all = {a, ~a}, y = u, z = u.low;
endmodule
