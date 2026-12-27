// @test: elab
// @desc: enum values that the base type cannot hold, given or counted up, are errors; cut off zeros and signs are not
// @lrm: 6.19
// @top: top
// @expect: error
// @diag: E-ENUM-VALUE
module top (output logic [1:0] y);
  typedef enum logic [1:0] {A = 3, B} counted;
  typedef enum logic [1:0] {C = 5, D = 1} given;
  typedef enum logic [1:0] {E = -1} negative;
  typedef enum logic signed [1:0] {F = 1, G} counted_signed;
  typedef enum logic signed [1:0] {H = -2, I, J, K} all_signed;
  typedef enum bit [1:0] {L = 0, M[3]} all;
  assign y = A;
endmodule
