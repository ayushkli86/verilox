// @test: elab
// @desc: a module that instantiates itself with a narrower interface ends; three levels
// @lrm: 25.3, 27.5
// @top: top
interface bus #(parameter int W = 8);
  logic [W-1:0] d;
endinterface

module parity (bus b, output logic q);
  if (b.W > 1) begin : split
    bus #(.W(b.W / 2)) half ();
    assign half.d = b.d[b.W/2-1:0] ^ b.d[b.W-1:b.W/2];
    parity p (.b(half), .q(q));
  end else begin : last
    assign q = b.d[0];
  end
endmodule

module top (input logic [3:0] x, output logic q);
  bus #(.W(4)) i ();
  assign i.d = x;
  parity p (.b(i), .q(q));
endmodule
