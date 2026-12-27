// @test: codegen
// @desc: a function of the module reads signals of generate blocks by their name in the elaborated output, and comes after them
// @lrm: VLX-EMIT, 13.4, 27.6
// @top: top
module top (input logic [3:0] a, output logic [3:0] w, x);
  if (1) begin : blk
    logic [3:0] t;
    assign t = a << 1;
  end
  for (genvar i = 0; i < 2; i++) begin : g
    logic [3:0] t;
    assign t = a + i;
  end
  function automatic logic [3:0] f(); return blk.t; endfunction
  function automatic logic [3:0] h(logic [3:0] t); return g[1].t ^ t; endfunction
  assign w = f();
  assign x = h(a);
endmodule
