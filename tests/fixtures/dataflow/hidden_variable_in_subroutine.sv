// @test: dataflow
// @desc: a subroutine that has a variable of its own in a block still changes the one of the module with that name
// @lrm: VLX-DATAFLOW, 9.3.4, 13.3, 13.4, 6.21
// @top: top
module top (input logic [3:0] a, input logic en, output logic [3:0] n, y, z);
  function automatic logic [3:0] f(input logic [3:0] x);
    begin : inner
      logic [3:0] n;
      n = x;
      f = ~n;
    end
    n = x + 1;
  endfunction
  always_comb y = f(a);
  int m;
  always_comb begin
    m = 3;
    z = 0;
    if (en) for (int m = 0; m < 2; m++) z[m] = a[m];
    for (int i = 2; i < m; i++) z[i] = a[i];
  end
endmodule
