// @test: dataflow
// @desc: an arbiter reads and drives the elements of an array of interface ports, connected by position
// @lrm: VLX-DATAFLOW, 25.3, 25.5
// @top: top
interface chan (input logic clk);
  logic req, gnt;
  modport slave (input clk, req, output gnt);
endinterface

module arbiter (chan.slave p [0:1], output logic busy);
  assign p[0].gnt = p[0].req;
  always_ff @(posedge p[1].clk) p[1].gnt <= p[1].req & ~p[0].req;
  assign busy = p[0].gnt | p[1].gnt;
endmodule

module top (input logic clk, a, b, output logic x, y, busy);
  chan c [8:7] (.clk);
  assign c[8].req = a, c[7].req = b;
  assign x = c[8].gnt, y = c[7].gnt;
  arbiter u (.p(c), .busy);
endmodule
