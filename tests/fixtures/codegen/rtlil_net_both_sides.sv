// @test: codegen
// @desc: a net that its module and one above drive with z is an inout port
// @lrm: VLX-RTLIL, 6.6, 23.6
// @top: top
module bus (input logic [1:0] d, input logic en, output logic [1:0] q);
  wire [1:0] n;
  assign n = en ? d : 2'bz;
  assign q = n;
endmodule

module mid (input logic [1:0] d, input logic en, output logic [1:0] q);
  bus b (.d, .en, .q);
endmodule

module top (input logic [1:0] a, b, input logic e, f, output logic [1:0] y, z);
  mid m (a, e, y);
  assign m.b.n = f ? b : 2'bz;
  assign z = m.b.n;
endmodule
