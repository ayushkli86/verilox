// @test: codegen
// @desc: names of a generate block around an instance, read and written in the module of the instance
// @lrm: VLX-RTLIL, 23.6, 23.8, 27.4
// @top: top
module leaf (input logic d, output logic y);
  assign y = par.k;
  assign outer.w = d;
endmodule

module mid (input logic a, output logic y, z);
  if (1) begin : outer
    logic w;
    if (1) begin : par
      logic k;
      assign k = ~a;
      leaf u (.d(a), .y(y));
    end
    assign z = w;
  end
endmodule

module top (input logic a, b, output logic [1:0] y, z);
  mid m1 (.a(a), .y(y[0]), .z(z[0]));
  mid m2 (.a(b), .y(y[1]), .z(z[1]));
endmodule
