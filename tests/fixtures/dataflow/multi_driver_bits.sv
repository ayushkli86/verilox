// @test: dataflow
// @desc: the report of a second driver names the bits that both drive
// @lrm: VLX-DATAFLOW, 10.3.2
// @top: top
// @expect: warning
// @diag: W-MULTI-DRIVER
module top (input logic [63:0] a, output wire [63:0] y, z);
  assign y[31:0] = a[31:0];
  assign y[63:31] = a[63:31];
  assign z = a;
  assign z = ~a;
endmodule
