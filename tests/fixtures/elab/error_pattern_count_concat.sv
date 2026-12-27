// @test: elab
// @desc: an array concatenation with the wrong number of elements
// @lrm: 10.9, 7.4
// @expect: error
// @diag: E-PATTERN-COUNT
// @top: top
module sub (input logic [7:0] p [2]);
endmodule
module top (input logic [7:0] i);
  typedef struct packed {logic hi, lo;} pair_t;
  localparam int A [2] = {1, 2, 3};
  localparam int B [2] = '{1, 2, 3};
  localparam pair_t [0:2] C = '{'{1, 0}, '{0, 1}, '{1, 1}};
  localparam logic [3:0] D = '{1, 0};
  logic [7:0] few [3], good [3], two [2];
  assign few = {i, i};
  assign two = {i, i};
  assign good = {two, i};
  sub u (.p({i, two}));
  sub v (.p({good[0:1]}));
endmodule
