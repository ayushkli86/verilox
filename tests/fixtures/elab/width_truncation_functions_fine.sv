// @test: elab
// @desc: no warning for a function that nothing calls, a branch that a parameter rules out and constants that fit
// @lrm: VLX-LINT, 13.4, 13.4.1, 11.6
// @top: top
module top (input logic [7:0] a, output logic [7:0] y);
  parameter bit WIDE = 0;
  function automatic logic [3:0] unused(input logic [7:0] v);
    return v;
  endfunction
  function automatic logic [7:0] f(input logic [7:0] v);
    logic [3:0] low = 32'd9;
    if (WIDE) return {v, v};
    f = 32'd200;
    return v ^ {low, low};
  endfunction
  assign y = f(a);
endmodule
