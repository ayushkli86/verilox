// @test: dataflow
// @desc: the arguments of a call inside a port connection are not taken for connections of the instance
// @lrm: 23.3.2, 13.4
// @top: top
module leaf (input logic [3:0] a, b, output logic [3:0] y);
  assign y = a ^ b;
endmodule

module top (input logic [3:0] p, q, output logic [3:0] y, z);
  function automatic logic [3:0] f(input logic [3:0] m, n);
    return m & n;
  endfunction
  leaf u0 (.a(f(p, q)), .b(f(q, 4'd3)), .y(y));
  leaf u1 (f(p, 4'd1), q, z);
endmodule
