// @test: preprocess
// @desc: of headers included three times only the text that the guard covers is skipped: not text after it, an else branch or text under a macro that is never defined
// @lrm: 22.4, 22.6
// @include: inc
module text;
`include "guard_and_text.svh"
`include "guard_and_text.svh"
`include "guard_and_text.svh"
endmodule
module other;
`include "guard_with_else.svh"
`include "guard_with_else.svh"
`include "guard_with_else.svh"
endmodule
module each;
`include "guard_never_set.svh"
`include "guard_never_set.svh"
`include "guard_never_set.svh"
endmodule
module nested;
`include "guard_nested.svh"
`include "guard_nested.svh"
`include "guard_nested.svh"
endmodule
