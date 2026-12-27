// @test: dataflow
// @desc: drivers of a net through inout ports are compared bit by bit, and bits of a port outside its net are not driven by it
// @expect: warning
// @lrm: VLX-DATAFLOW, 23.3
// @diag: W-PORT-WIDTH
// @top: top
module half (inout wire [1:0] p, input logic d, en, output logic [1:0] q);
  assign p = {d, en ? d : 1'bz};
  assign q = p;
endmodule

module low (inout wire [3:0] p, output logic [1:0] q);
  assign q = p[1:0];
endmodule

module top (input logic a, b, c, d, output logic [1:0] w, x, y, output wire [1:0] z);
  wire [1:0] n;
  wire one, two;
  half h1 (.p(n), .d(a), .en(b), .q(x));
  assign n[0] = c;
  half h2 (.p({one, two}), .d(a), .en(b), .q(y));
  half h3 (.p({z[1], two}), .d(c), .en(d), .q());
  assign z[0] = one;
  low l (.p(n), .q(w));
endmodule
