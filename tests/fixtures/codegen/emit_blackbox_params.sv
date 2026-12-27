// @test: codegen
// @desc: elaborated output keeps the parameters of black-box cells, given by name, position or defparam
// @lrm: VLX-EMIT, 23.10, 5.9
// @top: top
// @blackbox
// @expect: warning
// @diag: W-DEFPARAM
module top (input logic a, output logic [4:0] y);
  VENDOR_CELL #(.NAME("a  \"b\""), .RATE(1.5), .MASK(4'b1x0z), .T(logic [3:0])) u (.i(a), .o(y[0]));
  VENDOR_CELL #("SDP", 2) v (.i(a), .o(y[1]));
  for (genvar i = 0; i < 2; i++) begin : g
    VENDOR_CELL #(.DEPTH(i + 1)) w (.i(a), .o(y[2 + i]));
  end
  VENDOR_CELL x (.i(a), .o(y[4]));
  defparam x.DEPTH = 8;
endmodule
