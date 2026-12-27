// @test: codegen
// @desc: elaborated output names a signal of another round by the value of a computed index, and tells a bit from a net of that name
// @lrm: VLX-EMIT, 27.4, 23.6
// @top: top
module top #(parameter int N = 3) (input logic [1:0] a, input logic \a[0] , output logic y, z, w);
  for (genvar i = 0; i < N; i++) begin : g
    logic q;
    if (i == 0) assign q = a[0];
    else assign q = ~g[i-1].q ^ a[1];
  end
  assign y = g[N-1].q;
  assign z = a[0];
  assign w = \a[0] ;
endmodule
