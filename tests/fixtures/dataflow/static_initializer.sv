// @test: dataflow
// @desc: a local variable with an initializer is static where nothing says automatic, so its value when it is declared is unknown if it changes or the initializer reads a signal; a variable that is set first, never changes or is declared in an initial block is not reported
// @lrm: VLX-DATAFLOW, 6.21, 13.3.1, 13.4.2
// @top: top
// @expect: warning
// @diag: W-INIT-ONCE
// @diag: W-UNFOLLOWED
module top (input logic [3:0] a, b, output logic [3:0] v, w, x, y, z);
  function logic [3:0] add(input logic [3:0] p);
    logic [3:0] sum = 0;
    sum = sum + p;
    return sum;
  endfunction
  function automatic logic [3:0] fresh(input logic [3:0] p);
    logic [3:0] sum = 1;
    sum = sum + p;
    return sum;
  endfunction
  always_comb v = add(a);
  always_comb w = fresh(a);
  always_comb begin
    logic [3:0] t = a & b;
    x = t;
  end
  always_comb begin
    int i = 0;
    logic [3:0] t = 0, by = 2;
    t = a + by;
    for (i = 0; i < 4; i++) y[i] = t[3-i];
  end
  always_comb begin
    automatic logic [3:0] t = a & b;
    z = t;
  end
  initial begin
    int i = 0;
    i++;
  end
endmodule
