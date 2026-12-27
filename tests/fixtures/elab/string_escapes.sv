// @test: elab
// @desc: escape sequences in string literals are one character: letters, octal and hexadecimal codes, a quote, a backslash, and a line end that is left out
// @lrm: 5.9
// @top: top
module top;
  localparam logic [31:0] LETTERS = "a\n\t\\";
  localparam logic [31:0] OTHERS = "\v\f\a\"";
  localparam logic [31:0] CODES = "\101\x42\7\0";
  localparam logic [15:0] HIGH = "\377\xfe";
  localparam logic [15:0] SPLIT = "a\
b";
  localparam int SIZE = $bits("a\nb");  // 24
  localparam bit SAME = "\x41" == "A";
  localparam string S = "\x41\102C";    // ABC
  localparam int LEN = S.len();         // 3
endmodule
