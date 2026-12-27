// @test: codegen
// @desc: elaborated output leaves both variables of a for header alone when a generate block has signals with their names
// @lrm: VLX-EMIT, 12.7.1, 23.9, 27.4
// @top: top
module top (input logic [3:0] a, output logic [3:0] y, output logic [1:0] z);
  for (genvar g = 0; g < 2; g++) begin : b
    logic i, j;
    logic [1:0] t;
    assign i = a[g], j = i;
    always_comb for (int i = 0, j = 1; i < 2; i++, j--) t[i] = a[2*g+j];
    assign y[2*g+:2] = t;
    assign z[g] = j;
  end
endmodule
