// @test: dataflow
// @desc: a port of an old header that stands for a port of another name
// @lrm: VLX-DATAFLOW, 23.2.2.1
// @top: top
module leaf (.p(a), .y(z));
  input [3:0] a;
  output z;
  assign z = ^a;
endmodule
module top (input [3:0] p, output y);
  leaf u (.p(p), .y(y));
endmodule
