// @test: codegen
// @desc: elaborated output keeps a member name that is a key when a constant of the generate block has the same name
// @lrm: VLX-EMIT, 10.9.2, 27.4
// @top: top
module top (input logic [3:0] i, output logic [7:0] o);
  if (1) begin : g
    typedef struct packed {logic [3:0] d; logic [3:0] e;} pair_t;
    localparam int d = 1;
    pair_t x;
    assign x = '{d: i, e: 4'(d)};
    assign o = x;
  end
endmodule
