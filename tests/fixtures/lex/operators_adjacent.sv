// @test: lex
// @desc: operators written without spaces between them take the longest match each
// @lrm: 5.5, 11.3
module operators_adjacent (
    input  logic signed [3:0] a, b,
    output logic [3:0] y0, y1,
    output logic z0, z1, z2, z3, z4, z5
);
  assign y0=a&~b;
  assign y1=a^~b;
  assign z0=a&&~&b;
  assign z1=a||~|b;
  assign z2=a<-1;
  assign z3=a>-b;
  assign z4=a<=-b;
  assign z5=!a==?-b;
endmodule
