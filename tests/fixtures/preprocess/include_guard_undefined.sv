// @test: preprocess
// @desc: a header is read again when its guard is undefined, however often it was skipped before
// @lrm: 22.4, 22.5, 22.6
// @include: inc
module a;
`include "guard_undefined.svh"
`include "guard_undefined.svh"
`include "guard_undefined.svh"
endmodule
`undef GUARD_UNDEFINED_SVH
module b;
`include "guard_undefined.svh"
`include "guard_undefined.svh"
endmodule
