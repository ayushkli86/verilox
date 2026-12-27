// @test: elab
// @desc: a generic interface port of a top module has no interface to take names from
// @lrm: 25.3
// @top: top
// @expect: error
// @diag: E-INTERFACE-PORT
module top (interface b, output logic y);
  assign y = b.valid;
endmodule
