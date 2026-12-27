// @test: elab
// @desc: ports connected by name alone or by .* to signals of another width; an instance array takes a signal as wide as all its ports or one element each
// @lrm: 23.3.2.3, 23.3.2.4, 23.3.3.5
// @top: top
// @expect: warning
// @diag: W-PORT-WIDTH
module leaf (input logic [7:0] a, input logic en, output logic [7:0] y);
  assign y = en ? a : 8'd0;
endmodule

module top (input logic [3:0] a, input logic [1:0] en, output logic [7:0] y,
            output logic [15:0] z, output logic [7:0] q [2]);
  leaf u (.a, .en(en[0]), .y);
  leaf v (.*, .a(8'd1), .y(z[7:0]));
  leaf w [2] (.a(8'd2), .en, .y(q));
endmodule
