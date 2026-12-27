// @test: dataflow
// @desc: a call is not constant when the function reads through an interface, an instance, a block or a name above
// @lrm: VLX-DATAFLOW, 13.4, 23.6, 23.8
// @top: top
interface ifc;
  logic [3:0] d;
endinterface

module leaf (ifc b, input logic [3:0] a, output logic [3:0] y, z);
  logic [3:0] own;
  assign own = ~a;
  function automatic logic [3:0] f(); return b.d + 1; endfunction
  function automatic logic [3:0] g(logic [3:0] k); return top.a ^ k; endfunction
  assign y = f();
  assign z = g(4'd3);
endmodule

module top (input logic [3:0] a, output logic [3:0] y, z, v, w);
  ifc i ();
  assign i.d = a;
  leaf u (i, a, y, z);
  if (1) begin : blk
    logic [3:0] t;
    assign t = a << 1;
  end
  function automatic logic [3:0] h(); return u.own; endfunction
  function automatic logic [3:0] k(); return blk.t; endfunction
  assign v = h();
  assign w = k();
endmodule
