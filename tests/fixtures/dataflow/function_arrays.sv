// @test: dataflow
// @desc: unpacked arrays keep all elements as locals, arguments and results of a function and as locals of a process
// @lrm: VLX-DATAFLOW, 7.4, 10.9, 13.4
// @top: top
package types;
  typedef logic [2:0] pair_t [2];
endpackage
module top import types::*; (
  input logic [2:0] a, b, input logic s, output logic [2:0] local_first, picked, swapped, copied
);
  function automatic logic [2:0] first(input logic [2:0] x, y);
    logic [2:0] t [2], u [2];
    t = '{x, y};
    u = t;
    return u[0];
  endfunction
  function automatic pair_t swap(input pair_t p);
    return '{p[1], p[0]};
  endfunction
  pair_t given, back;
  assign given = '{a, b};
  assign back = swap(given);
  assign local_first = first(a, b);
  assign swapped = back[0];
  assign picked = back[s];
  always_comb begin
    pair_t t, u;
    t = '{a, b};
    u = t;
    copied = u[1];
  end
endmodule
