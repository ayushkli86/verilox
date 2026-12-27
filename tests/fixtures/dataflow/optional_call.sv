// @test: dataflow
// @desc: calls and increments behind '&&', '||' and '?:' change something only when they are evaluated, and those in a condition before the branch runs
// @lrm: VLX-DATAFLOW, 11.3.5, 11.4.2, 11.4.11, 13.5
// @top: top
module top (input logic a, b, d, input logic [3:0] n, output logic y, copy, z, side, either,
            output logic [3:0] count, seen);
  function automatic logic invert(input logic i, output logic o);
    o = i;
    return ~i;
  endfunction
  function automatic logic note(input logic i);
    side = i;
    return ~i;
  endfunction
  always_comb begin
    copy = 1'b0;
    y = a && invert(b, copy);
  end
  always_comb begin
    side = 1'b0;
    z = a ? note(b) : d;
  end
  always_comb either = a || invert(b, either);
  always_comb begin
    count = n;
    seen = 4'd0;
    if (a && count++ == 4'd3) seen = count;
  end
endmodule
