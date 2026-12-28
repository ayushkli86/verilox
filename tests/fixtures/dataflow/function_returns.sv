// @test: dataflow
// @desc: a return ends a function also inside a loop, and statements after it only run on the other paths
// @lrm: VLX-DATAFLOW, 12.8, 13.4.1
// @top: top
// @expect: ok
module top (input logic [2:0] req, input logic [3:0] a, b, output logic [1:0] first, output logic [3:0] y, z);
  function automatic logic [1:0] lowest(input logic [2:0] from);
    for (int i = 0; i < 3; i++) if (from[i]) return 2'(i);
    return 2'd3;
  endfunction
  function automatic logic [3:0] limit(input logic [3:0] x, top);
    logic [3:0] sum;
    if (x == 0) return top;
    sum = x + 4'd1;
    if (sum > top) return top;
    return sum;
  endfunction
  function automatic logic [3:0] low(input logic [7:0] x, input logic all);
    if (!all) return 0;
    return 4'(x);
  endfunction
  assign first = lowest(req);
  assign z = low({a, b}, req[0]);
  assign y = limit(a, b);
endmodule
