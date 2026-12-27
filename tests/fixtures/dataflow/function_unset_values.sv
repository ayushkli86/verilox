// @test: dataflow
// @desc: a variable or result that a function does not assign on every path is x there, or 0 with a 2-state type, and makes no latch
// @lrm: VLX-DATAFLOW, 6.8, 13.4.1, 13.4.2
// @top: top
// @expect: ok
module top (input logic a, output logic four, output logic [3:0] two, local_four, local_two);
  function automatic logic set(input logic x);
    if (x) set = 1'b1;
  endfunction
  function automatic bit [3:0] count(input logic x);
    if (x) count = 4'd5;
  endfunction
  function automatic logic [3:0] both(input logic x, kind);
    logic [1:0] f;
    bit [1:0] t;
    if (x) begin f = 2'd1; t = 2'd1; end
    return kind ? {2'd0, f} : {2'd0, t};
  endfunction
  assign four = set(a);
  assign two = count(a);
  assign local_four = both(a, 1'b1);
  always_comb local_two = both(a, 1'b0);
endmodule
