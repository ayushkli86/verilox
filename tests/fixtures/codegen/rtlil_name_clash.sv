// @test: codegen
// @desc: nets, cells and memories whose names are equal in RTLIL stay apart
// @lrm: VLX-RTLIL, 5.6, 23.3
// @top: top
module inv (input logic a, output logic o);
  assign o = ~a;
endmodule

module top (input logic a, \p[1] , output logic [1:0] y, output logic z);
  wire \u[0] = a;
  inv u [1:0] (.a(a), .o(y));
  inv p [1:0] (.a(\p[1] ), .o());
  assign z = \u[0] ;
endmodule
