// @test: dataflow
// @desc: enum constants, parameters, array elements and structure members of instances above and below, of an interface, a generate block and a package variable are constants
// @lrm: VLX-DATAFLOW, 23.6, 23.8, 6.19, 6.20.6, 25.3
// @top: top
package p;
  const logic [5:0] LIM = 6'd41;
endpackage

interface link;
  typedef enum logic [1:0] {IDLE, REQ, ACK} state_t;
  state_t st;
endinterface

module engine #(parameter int K = 1) (input logic go, output logic run);
  typedef enum logic [1:0] {OFF, WARM = 2'(K), HOT} state_t;
  typedef struct packed {logic [2:0] hi; logic [4:0] lo;} cfg_t;
  localparam cfg_t CFG = '{hi: 3'(K), lo: 5'd9};
  localparam int TAB [3] = '{K, K + 1, K + 2};
  localparam logic signed [3:0] NEG = -4'sd3;
  state_t st;
  assign st = go ? HOT : WARM;
  assign run = st == HOT;
endmodule

module monitor (link l, output logic y);
  assign y = l.st == l.REQ;
endmodule

module leaf (output logic [7:0] up);
  assign up = top.OFS + top.g[1].L;
endmodule

module top (
    input logic go, input logic [1:0] i, output logic [1:0] warm, output logic hot, same, req,
    output logic [4:0] lo, output logic [7:0] elem, at, neg, up, output logic [5:0] lim
);
  localparam logic [7:0] OFS = 8'd7;
  link l ();
  assign l.st = l.ACK;
  engine #(.K(2)) u (.go, .run());
  engine v (.go, .run());
  monitor m (.l, .y(req));
  leaf f (.up);
  for (genvar k = 0; k < 2; k++) begin : g
    localparam logic [7:0] L = 8'(10 * k);
  end
  assign warm = u.WARM;
  assign hot = u.st == u.HOT;
  assign same = v.HOT == u.WARM;
  assign lo = u.CFG.lo;
  assign elem = u.TAB[1];
  assign at = u.TAB[i][7:0];
  assign neg = u.NEG;
  assign lim = p::LIM + 6'd1;
endmodule
