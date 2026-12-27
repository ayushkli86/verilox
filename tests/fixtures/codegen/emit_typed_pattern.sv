// @test: codegen
// @desc: elaborated output keeps the type in front of a pattern, renamed when a generate block declares it
// @lrm: VLX-EMIT, 10.9, 27.4
// @top: top
module leaf #(parameter int A [2] = '{0, 0}) (output logic [7:0] y);
  assign y = A[0] + A[1];
endmodule
module top (input logic [3:0] a, output logic [7:0] y [2], z);
  localparam int N = 4;
  for (genvar i = 0; i < 2; i++) begin : g
    typedef struct packed {logic [N-1:0] f, g;} st;
    logic [int'(N)-1:0] w;
    assign w = a + i;
    assign y[i] = st'{f: w, g: st'{f: i, g: w}.f};
  end
  leaf #(.A('{N, 3})) u (.y(z));
endmodule
