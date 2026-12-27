// @test: dataflow
// @desc: an inout port and its net are one: what a pad drives reaches the net and the other pads
// @lrm: VLX-DATAFLOW, 23.3
// @top: top
module pad (inout wire [1:0] p, input logic oe, input logic [1:0] d, output logic [1:0] q);
  assign p = oe ? d : 2'bz;
  assign q = p;
endmodule

module low (inout wire [1:0] p, input logic d);
  assign p[0] = d;
endmodule

module keep (inout wire [1:0] p, input logic d);
  low l (.p, .d);
endmodule

module top (input logic oe1, oe2, input logic [1:0] d1, d2, input logic d, e,
            output logic [1:0] q1, q2, z, inout wire [1:0] io);
  wire [1:0] bus, own;
  pad a (.p(bus), .oe(oe1), .d(d1), .q(q1));
  pad b (.p(bus), .oe(oe2), .d(d2), .q(q2));
  keep k (.p(own), .d);
  assign own[1] = e;
  assign z = own;
  pad c (.p({io[0], io[1]}), .oe(oe1), .d(d1), .q());
endmodule
