// @test: codegen
// @desc: rtlil of interface signals that a module drives in part: an output for the bits that it or a module below drives and an input for the rest, also for one member of the element at a run-time index
// @lrm: VLX-RTLIL, 25.3, 25.5
// @top: top
interface bus (input logic clk);
  typedef struct packed { logic valid; logic [2:0] data; } entry_t;
  logic [7:0] d;
  logic [1:0] at;
  entry_t e [4];
  modport m (input clk, at, output d, e);
endinterface

module low (bus.m b, input logic [3:0] x);
  assign b.d[3:0] = x;
  always @(posedge b.clk) b.e[b.at].data <= x[2:0];
endmodule

module wrap (bus.m b, input logic [3:0] x, output logic [3:0] y);
  low u (.b(b), .x(x));
  assign y = b.d[7:4] ^ b.d[3:0];
endmodule

module top (input logic clk, input logic [3:0] x, input logic [1:0] at,
            output logic [3:0] y, output logic [7:0] q, output logic [15:0] e);
  bus b (.clk(clk));
  wrap u (.b(b), .x(x), .y(y));
  assign b.d[7:4] = ~x, b.at = at;
  always @(posedge clk) b.e[at].valid <= x[3];
  assign q = b.d, e = {b.e[0], b.e[1], b.e[2], b.e[3]};
endmodule
