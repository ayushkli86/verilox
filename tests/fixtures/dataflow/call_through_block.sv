// @test: dataflow
// @desc: functions of a generate block, called by their path from outside it and from another module
// @lrm: VLX-DATAFLOW, 13.4, 23.6, 27.4
// @top: top
module child (input logic [3:0] k);
  if (1) begin : g
    function automatic logic [3:0] mix(input logic [3:0] v);
      return v ^ k;
    endfunction
  end
endmodule

module top (input logic [3:0] a, b, output logic [3:0] x, y);
  child u (.k(b));
  for (genvar i = 0; i < 2; i++) begin : h
    function automatic logic [3:0] add(input logic [3:0] v);
      return v + i + 1;
    endfunction
  end
  assign x = u.g.mix(a);
  assign y = h[1].add(a);
endmodule
