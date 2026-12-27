// @test: codegen
// @desc: a module used with interfaces of two widths, or through two modports, is written once for each in elaborated output
// @lrm: VLX-EMIT, 25.3, 25.5
// @top: top
interface bus #(parameter int W = 8);
  logic [W-1:0] d;
  modport slave (input d);
endinterface

module widen (interface b, output logic [15:0] q);
  if (b.W > 8) begin : wide
    assign q = b.d;
  end else begin : narrow
    assign q = {b.d, 8'hff};
  end
endmodule

module top (input logic [15:0] x, output logic [15:0] q0, q1, q2, q3);
  bus #(16) i ();
  bus #(8) j ();
  bus #(8) k ();
  assign i.d = x, j.d = x[7:0], k.d = x[15:8];
  widen u0 (.b(i), .q(q0));
  widen u1 (.b(j), .q(q1));
  widen u2 (.b(k), .q(q2));
  widen u3 (.b(k.slave), .q(q3));
endmodule
