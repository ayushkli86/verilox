// @test: dataflow
// @desc: a scan test does not control an asynchronous reset that only a black box makes, but one that it combines from inputs
// @lrm: VLX-DATAFLOW, VLX-NETLIST, 9.4.2.2
// @top: top
// @blackbox
// @scan: top.q
module top (input logic c, a, b, d, output logic q, r);
  wire por_n, both_n;
  POR u_por (.Y(por_n));
  AND2 u_and (.A(a), .B(b), .Y(both_n));
  always_ff @(posedge c or negedge por_n) if (!por_n) q <= 1'b0; else q <= d;
  always_ff @(posedge c or negedge both_n) if (!both_n) r <= 1'b0; else r <= d;
endmodule
