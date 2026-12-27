// @test: parse
// @desc: the type in a for header holds for the names after it, a new type for those after that, and without a type each entry is an assignment
// @lrm: 12.7.1
module m (input logic [7:0] a, output logic [7:0] y, z);
  typedef logic [3:0] nib_t;
  int i, j;
  always_comb begin
    for (int i = 0, j = 7; i < 8; i++, j--) y[i] = a[j];
    for (nib_t k = 0, l = 7, byte n = 1; k < 8; k++, l--) z[k] = a[l] ^ n[0];
  end
  initial for (i = 0, j = 5; i < j; i++) j--;
endmodule
