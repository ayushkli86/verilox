// @test: dataflow
// @desc: alias joins nets, bit by bit
// @lrm: VLX-DATAFLOW, 10.11
// @top: top
module top (input logic [3:0] a, input logic s, output wire [3:0] y, output logic z);
  wire [3:0] n, m;
  wire b1, b2, c1, c2;
  alias y = n = m;
  assign m[1:0] = a[1:0];
  assign n[3:2] = ~a[3:2];
  alias {b1, c1} = {b2, c2};
  assign b1 = s ? a[0] : 1'bz;
  assign b2 = s ? 1'bz : a[1];
  assign c2 = a[2];
  assign z = b2 ^ c1;
endmodule
