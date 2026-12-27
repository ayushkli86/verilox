// @test: codegen
// @desc: elaborated output renames the value of a default item, not a key
// @lrm: VLX-EMIT, 10.9.1, 27.4
// @top: top
module top (input logic [3:0] a, output logic [7:0] y [2]);
  typedef struct packed {logic [3:0] w, x;} s_t;
  for (genvar i = 0; i < 2; i++) begin : g
    logic [3:0] w;
    s_t s;
    assign w = a + i;
    assign s = '{w: w + 1, default: w};
    assign y[i] = s;
  end
endmodule
