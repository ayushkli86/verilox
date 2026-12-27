// @test: dataflow
// @desc: a reset does not end synchronously in a register that loads a constant when nothing follows it or other logic reads it
// @lrm: VLX-DATAFLOW, 9.4.2.2
// @top: top
module top (input logic ca, cb, d, x, output logic single, p, good, output logic [7:0] cfg);
  logic ra_n;
  logic [1:0] read, sync;
  always_ff @(posedge ca) ra_n <= d;
  always_ff @(posedge cb or negedge ra_n) if (!ra_n) single <= 1'b0; else single <= 1'b1;
  always_ff @(posedge cb or negedge ra_n) if (!ra_n) cfg <= 8'h00; else cfg <= 8'h5a;
  always_ff @(posedge cb or negedge ra_n) if (!ra_n) read <= '0; else read <= {read[0], 1'b1};
  always_ff @(posedge cb or negedge ra_n) if (!ra_n) sync <= '0; else sync <= {sync[0], 1'b1};
  always_ff @(posedge cb) p <= read[0] & x;
  assign good = sync[1] & read[1];
endmodule
