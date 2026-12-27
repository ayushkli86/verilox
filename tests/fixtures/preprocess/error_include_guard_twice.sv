// @test: preprocess
// @desc: an error in a guarded header is reported for the include that compiles it only
// @lrm: 22.4, 22.6, 22.7
// @include: inc
// @expect: error
// @diag: E-BAD-DIRECTIVE
module m;
`include "guard_bad_directive.svh"
`include "guard_bad_directive.svh"
`include "guard_bad_directive.svh"
endmodule
