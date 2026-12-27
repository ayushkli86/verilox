// @test: codegen
// @desc: rtlil of unsized literals that start with x or z in wide contexts: a released bus, a branch, a casez label, a wildcard comparison and a port
// @lrm: VLX-RTLIL, 5.7.1
// @top: top
module leaf (input logic [39:0] i, output logic [39:0] o);
  assign o = ~i;
endmodule
module top (input logic oe, input logic [39:0] d, inout wire [39:0] bus,
            output logic [39:0] o, output logic e, c);
  assign bus = oe ? d : 'hz;
  leaf u (.i(oe ? d : 'hx5), .o(o));
  assign e = d ==? 'bz101;
  always_comb
    casez (d)
      'bz11: c = 1'b1;
      default: c = 1'b0;
    endcase
endmodule
