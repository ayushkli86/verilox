// @test: codegen
// @desc: elaborated output names a signal, a constant and a function of a generate block of an instance above, and an instance above by the module that is written
// @lrm: VLX-EMIT, 23.6, 23.8, 23.8.1, 27.4
// @top: top
module leaf (input logic a, output logic y, z, output logic [3:0] c);
  assign y = top.g[1].s ^ a;
  assign z = flip(a) ^ mid.k;
  assign c = top.g[1].L;
endmodule

module mid #(parameter int W = 1) (input logic a, output logic y, z, output logic [3:0] c);
  logic k;
  assign k = ^W;
  if (W > 0) begin : f
    function automatic logic flip(input logic x);
      return ~x;
    endfunction
    leaf u (.*);
  end
endmodule

module top (input logic a, output logic [1:0] y, z, output logic [3:0] c [2]);
  function automatic logic flip(input logic x);
    return x;
  endfunction
  for (genvar i = 0; i < 2; i++) begin : g
    localparam logic [3:0] L = 4'(i + 4);
    logic s;
    assign s = i == 1 ? a : ~a;
    mid #(.W(i + 1)) m (.a, .y(y[i]), .z(z[i]), .c(c[i]));
  end
endmodule
