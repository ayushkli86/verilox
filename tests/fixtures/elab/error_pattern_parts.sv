// @test: elab
// @desc: assignment patterns with parts that do not fit the type
// @lrm: 10.9.1, 10.9.2
// @expect: error
// @diag: E-PATTERN-COUNT
// @diag: E-UNDECLARED
// @top: top
module top (input logic [3:0] a, output logic [3:0] y);
  typedef struct packed {logic [3:0] x; logic [1:0][3:0] z;} s_t;
  s_t nested, name, missing, ok1, ok2, deep [2];
  logic [3:0] index [2], few [2], copies [3], ok3 [4];
  assign nested = '{a, '{a, a, a}};
  assign name = '{x: a, w: a, default: 0};
  assign missing = '{x: a};
  assign index = '{0: a, 2: a, default: 0};
  assign few = '{1: a};
  assign copies = '{2{a}};
  assign deep = '{default: '{1, 2}};
  assign ok1 = '{x: a, z: '{default: a}};
  assign ok2 = '{z: 0, default: a};
  assign ok3 = '{2{a, 4'd1}};
  assign y = ok1.x;
endmodule
