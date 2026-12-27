// @test: elab
// @desc: typedefs of an interface port that name something it does not declare, or a signal
// @lrm: 6.18, 25.3
// @top: top
// @expect: error
// @diag: E-UNKNOWN-TYPE
interface bus;
  logic d;
endinterface

module user (bus b);
  typedef b.word_t word_t;
  typedef b.d d_t;
  word_t w;
  d_t d;
endmodule

module top;
  bus b ();
  user u (.b(b));
endmodule
