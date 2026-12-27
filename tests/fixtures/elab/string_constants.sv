// @test: elab
// @desc: strings in constants: comparison, concatenation, characters, methods, the name of an enum value and a constant function that reads digits
// @lrm: 5.9, 11.4.5, 11.4.12, 6.19, 13.4.3
// @top: top
module top #(parameter string NAME = "fifo");
  typedef enum logic [1:0] {IDLE, BUSY = 2} state_t;
  localparam state_t ST = BUSY;
  localparam string TYPES [2] = '{"sync", "async"};
  localparam bit SAME = NAME == "fifo";
  localparam bit OTHER = TYPES[0] == TYPES[1];
  localparam bit BEFORE = NAME < "ram";
  localparam string FULL = {NAME, "_", TYPES[1]};
  localparam string TWICE = {2{NAME}};
  localparam int LEN = FULL.len();                  // 10
  localparam int BITS = $bits(NAME);                // 32
  localparam string PART = FULL.substr(5, 7);       // asy
  localparam string UPPER = NAME.toupper();
  localparam byte FIRST = NAME[0];                  // f
  localparam byte PAST = NAME[9];                   // 0
  localparam bit ORDER = NAME.compare("fife") > 0;
  localparam bit KNOWN = "async" inside {TYPES};
  localparam string STATE = ST.name();
  localparam string LETTERS = string'(24'h616263);  // abc
  function automatic int number(string s);
    number = 0;
    for (int i = 0; i < s.len(); i++) number = number * 10 + (s[i] - "0");
  endfunction
  localparam int N = number("1204");
endmodule
