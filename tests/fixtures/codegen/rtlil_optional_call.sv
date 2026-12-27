// @test: codegen
// @desc: rtlil of a call that assigns, where it may not be evaluated, assigns only when it is
// @lrm: VLX-RTLIL, 11.3.5, 13.5
// @top: top
module top (input logic en, input logic [3:0] a, output logic y, output logic [3:0] z);
  function automatic logic carry(input logic [3:0] x, output logic [3:0] o);
    {carry, o} = x + 4'd3;
  endfunction
  always_comb begin
    z = a;
    y = en && carry(a, z);
  end
endmodule
