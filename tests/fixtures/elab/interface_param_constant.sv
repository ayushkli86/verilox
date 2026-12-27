// @test: elab
// @desc: parameters and localparams of the bound interface are constants, also through a modport: P 12, H 6, q 12 bits, x 12 bits, scope wide
// @lrm: 25.3, 25.5
// @top: top
interface bus #(parameter int W = 8);
  localparam int H = W / 2;
  logic [W-1:0] data;
  modport slave (input data);
endinterface

module user (bus b, input logic [b.W-1:0] x);
  localparam int P = b.W, H = b.H;
  logic [b.W-1:0] q;
  assign q = x;
endmodule

module reader (bus.slave b, output logic [7:0] n);
  if (b.W == 12) begin : wide
    assign n = b.W / 2;
  end else begin : narrow
    assign n = 8'd0;
  end
endmodule

module top (input logic [11:0] x, output logic [7:0] n);
  bus #(.W(12)) i ();
  user u (.b(i), .x(x));
  reader r (.b(i), .n(n));
endmodule
