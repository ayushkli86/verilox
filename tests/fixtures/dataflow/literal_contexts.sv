// @test: dataflow
// @desc: a literal used several times takes the width and sign of each context, and a fill literal fills it
// @lrm: 5.7.1, 11.6.1, 11.8
// @top: top
module top (output logic [7:0] a, b, c, output logic [2:0] d,
            output logic signed [7:0] e, output logic [11:0] f,
            output logic [15:0] g, output logic [31:0] h);
  localparam real R = 2.5 * 2.5;
  assign a = '1;
  assign d = '1;
  assign b = 4'hF + 4'h1;
  assign c = {4'hF + 4'h1};
  assign e = 4'shF;
  assign f = {4'shF, 4'hF, '1 == 1'b1, 3'b0};
  assign g = "a";
  assign h = {$bits("a"), 8'("a"), byte'(R)};
endmodule
