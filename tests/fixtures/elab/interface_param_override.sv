// @test: elab
// @desc: constants of the bound interface as parameter overrides: N 11, 22 and 5
// @lrm: 25.3, 25.5, 23.10
// @top: top
interface bus #(parameter int W = 8);
  typedef struct packed { logic [7:0] id, len; } conf_t;
  localparam conf_t CONF = '{id: 8'd3, len: 8'd5};
  logic [W-1:0] data;
  modport slave (input data);
endinterface

module leaf #(parameter int N = 1) (output int q);
  assign q = N;
endmodule

module mid (bus.slave b, output int q0, q1, q2);
  leaf #(.N(b.W)) u0 (.q(q0));
  leaf #(b.W * 2) u1 (.q(q1));
  leaf #(.N(b.CONF.len)) u2 (.q(q2));
endmodule

module top (output int q0, q1, q2);
  bus #(.W(11)) i ();
  mid m (.b(i), .q0, .q1, .q2);
endmodule
