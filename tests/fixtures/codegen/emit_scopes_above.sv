// @test: codegen
// @desc: elaborated output names a signal by a generate block around an instance above, and gives the value of a constant of an instance beside it
// @lrm: VLX-EMIT, 23.6, 23.8, 27.4
// @top: top
module peer (input logic [3:0] a);
  localparam int C = 5;
  wire [3:0] v;
  assign v = ~a;
endmodule

module leaf (input logic [3:0] a, output logic [3:0] y);
  assign y = a ^ g.s ^ p.v ^ q[1].v ^ p.C[3:0];
endmodule

module sub (input logic [3:0] a, output logic [3:0] y);
  leaf l (.a(a), .y(y));
endmodule

module mid #(parameter int W = 1) (input logic [3:0] a, output logic [3:0] y);
  if (1) begin : g
    wire [3:0] s;
    assign s = a + W;
    sub u (.a(a), .y(y));
    peer p (.a(s));
    peer q [1:0] (.a(s));
  end
endmodule

module top (input logic [3:0] a, output logic [3:0] y, z);
  mid #(1) m0 (.a(a), .y(y));
  mid #(2) m1 (.a(a), .y(z));
endmodule
