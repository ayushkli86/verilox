// @test: dataflow
// @desc: a ref argument is the variable itself, also when a call reaches it by two names; a const ref argument can be used in an assign
// @lrm: VLX-DATAFLOW, 13.5.2, 13.4
// @top: top
module top (input logic [3:0] a, output logic [3:0] w, x, y, z);
  function automatic void two(ref logic [3:0] p, q);
    p = p + 1;
    q = q ^ 2;
  endfunction
  function automatic logic [3:0] inverse(const ref logic [3:0] k);
    return ~k;
  endfunction
  task automatic next(ref logic [3:0] p);
    p = a;
    x = w;
  endtask
  logic [3:0] t;
  always_comb begin
    y = a;
    two(y, y);
  end
  always_comb next(w);
  always_comb t = a;
  assign z = inverse(t);
endmodule
