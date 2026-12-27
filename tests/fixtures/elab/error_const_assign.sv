// @test: elab
// @desc: assignments to parameters, localparams, genvars and enum constants are errors, also through selects, ++, arguments, ports, gates and as the counter of a loop; a local variable of the same name is not
// @lrm: 6.20, 6.19, 10.3, 10.4, 27.4
// @top: top
// @expect: error
// @diag: E-CONST-ASSIGN
module child (output logic [3:0] o);
  assign o = 4'd1;
endmodule
module top #(parameter P = 1) (input logic a, output logic y, z, z2, output logic [1:0] w);
  localparam logic [3:0] L = 2;
  enum logic {IDLE, RUN} state;
  function logic f(input logic x);
    L = 4'd3;
    return x;
  endfunction
  task set(output logic [3:0] o);
    o = 4'd1;
  endtask
  assign L[0] = a;
  always_comb begin
    P = a;
    y = f(a);
  end
  always_comb {IDLE, state} = {a, a};
  always_comb set(L);
  child u (.o(L));
  buf (P, a);
  initial P++;
  always_comb for (L = 0; L < 2; L++) z = a;
  for (genvar g = 0; g < 2; g++) begin : b
    always_comb begin
      w[g] = a;
      g = 3;
    end
  end
  always_comb begin
    automatic logic L = a;
    L = !L;
    z2 = L;
    for (int P = 0; P < 2; P++) z2 ^= a;
  end
endmodule
