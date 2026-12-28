// @test: dataflow
// @desc: variables of blocks in initial procedures are signals when they are read by path
// @lrm: VLX-DATAFLOW, 9.2.1, 9.3.5, 23.6
// @top: top
module leaf (input logic [3:0] a, output logic [3:0] q);
  initial begin : i
    logic [3:0] t = 5;
    begin : n logic [3:0] k; k = 6; end
  end
  for (genvar x = 0; x < 2; x++) begin : h
    initial begin : j logic [3:0] t; t = 3 + x; end
  end
  final begin : f logic [3:0] z; z = 2; end
  assign q = i.t ^ a;
endmodule
module top (input logic [3:0] a, output logic [3:0] y, z, w);
  leaf u (.a, .q(y));
  assign z = u.i.n.k + a;
  assign w = u.h[1].j.t - a;
endmodule
