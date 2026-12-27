// @test: codegen
// @desc: elaborated output names the interface and modport of a port, its elements, and what the modport imports; .* then connects it
// @lrm: VLX-EMIT, 25.3, 25.5, 23.3.2.4
// @top: top
interface chan #(parameter int W = 4);
  logic [W-1:0] d;
  function automatic logic odd ();
    return ^d;
  endfunction
  modport sink (input d, import odd);
endinterface

module leaf (chan.sink p, output logic y);
  assign y = p.odd();
endmodule

module pair (interface p [2], output logic [1:0] y);
  leaf u0 (.p(p[0]), .y(y[0]));
  leaf u1 (.p(p[1]), .y(y[1]));
endmodule

module top (input logic [3:0] a, input logic [7:0] b, output logic y, output logic [1:0] z);
  chan p ();
  chan #(.W(8)) q [2] ();
  assign p.d = a, q[0].d = b, q[1].d = ~b;
  leaf u (.*);
  pair v (.p(q), .y(z));
endmodule
