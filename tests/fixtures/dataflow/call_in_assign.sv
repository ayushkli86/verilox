// @test: dataflow
// @desc: a function that writes a variable of the module, called in a continuous assignment, is reported
// @expect: warning
// @diag: W-UNFOLLOWED
// @lrm: VLX-DATAFLOW, 10.3, 13.4
// @top: top
module top (input logic [3:0] a, output logic y);
  logic [3:0] last;
  function automatic logic parity(input logic [3:0] x);
    last = x;
    return ^x;
  endfunction
  assign y = parity(a);
endmodule
