// @test: parse
// @desc: attributes on block declarations, members, modport ports and calls
// @lrm: 5.12
interface bus;
  logic r;
  modport p((* x *) input r);
endinterface
module top(input a, b, output logic y, z);
  typedef struct packed { (* x *) logic a; } s_t;
  function add(input a, b);
    (* keep *) logic t;
    t = a ^ b;
    return t;
  endfunction
  always_comb begin
    (* keep *) logic x;
    (* full_case *) x = a;
    y = x;
  end
  assign z = add (* mode = "cla" *) (a, b);
endmodule
