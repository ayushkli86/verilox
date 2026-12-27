// @test: codegen
// @desc: a call that assigns has no RTLIL form in a continuous assignment; W-UNFOLLOWED, E-RTLIL-UNSUPPORTED
// @lrm: VLX-RTLIL, 10.3, 13.5
// @top: top
// @expect: error
// @diag: E-RTLIL-UNSUPPORTED
// @diag: W-UNFOLLOWED
module top (input logic [3:0] a, output logic y, output logic [3:0] z);
  function automatic logic carry(input logic [3:0] x);
    {carry, z} = x + 4'd3;
  endfunction
  assign y = carry(a);
endmodule
