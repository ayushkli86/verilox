// @test: codegen
// @desc: elaborated output keeps the parameters of black boxes by name and by position, with those a defparam sets
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: VLX-EMIT, VLX-NETLIST, 23.10
// @blackbox
// @top: top
module top #(parameter int W = 4) (input logic a, output logic y, z, w);
  lut #(.INIT(16'h8000), .W(2 * W)) u (.a, .y(y));
  buffer #("FAST", 3) v (a, z);
  plain p (.i(a), .o(w));
  defparam u.INIT = 16'h6996, p.MODE = 2'b01;
endmodule
