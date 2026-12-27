// @test: dataflow
// @desc: a module reads a signal and an instance of the generate block that it is instantiated in, by the name of the block and by that of the instance
// @lrm: VLX-DATAFLOW, 23.8, 27.4
// @top: top
module peer (input logic a);
  logic v;
  assign v = ~a;
endmodule

module leaf (input logic a, output logic y);
  assign y = a ^ g[0].s ^ p.v ^ g[1].p.v;
endmodule

module top (input logic [1:0] a, output logic [1:0] y);
  for (genvar i = 0; i < 2; i++) begin : g
    logic s;
    assign s = a[i];
    leaf u (.a(a[i]), .y(y[i]));
    peer p (.a(a[1-i]));
  end
endmodule
