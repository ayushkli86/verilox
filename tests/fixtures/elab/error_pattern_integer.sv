// @test: elab
// @desc: an assignment pattern for an integer type has one value for each bit
// @lrm: 10.9.1
// @top: top
// @expect: error
// @diag: E-PATTERN-COUNT
module top (output int y, output byte z);
  assign y = '{1, 2};
  assign z = '{1, 0, 1, 0, 1, 0, 1, 0};
endmodule
