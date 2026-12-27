// @test: codegen
// @desc: a black-box cell gets the values of defparams, signed and real parameters, and the characters that string escapes stand for
// @lrm: VLX-RTLIL, 23.10, 5.9
// @top: top
// @blackbox
// @expect: warning
// @diag: W-DEFPARAM
module top (input logic a, output logic y, z);
  VENDOR_CELL #(.NAME("a\"b\n\001"), .RATE(1.5), .DEPTH(4), .MASK(4'h9)) u (.i(a), .o(y));
  VENDOR_CELL #(.DEPTH(4)) v (.i(a), .o(z));
  defparam v.DEPTH = 8, v.NAME = "v";
endmodule
