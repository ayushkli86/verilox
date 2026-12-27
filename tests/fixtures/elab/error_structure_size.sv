// @test: elab
// @desc: structures of structures that double in members at each level, without adding bits, are limited
// @lrm: 7.2
// @top: top
// @expect: error
// @diag: E-ELAB-LIMIT
module top;
  typedef struct {string a, b;} t0;
  typedef struct {t0 a, b, c, d;} t1;
  typedef struct {t1 a, b, c, d;} t2;
  typedef struct {t2 a, b, c, d;} t3;
  typedef struct {t3 a, b, c, d;} t4;
  typedef struct {t4 a, b, c, d;} t5;
  typedef struct {t5 a, b, c, d;} t6;
  typedef struct {t6 a, b, c, d;} t7;
  typedef struct {t7 a, b, c, d;} t8;
  t7 fits;
  t8 v;
endmodule
