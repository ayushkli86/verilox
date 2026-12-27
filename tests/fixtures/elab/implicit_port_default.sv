// @test: elab
// @desc: .* leaves a port at its default when nothing has its name, and connects parameters as .name does
// @lrm: 23.3.2.2, 23.3.2.4
// @top: top
module leaf (input logic [3:0] a, k, input logic en = 1'b1, output logic [3:0] y);
  assign y = (a ^ k) & {4{en}};
endmodule
module top (input logic [3:0] a, output logic [3:0] y, z);
  localparam logic [3:0] k = 3;
  leaf all (.*);
  if (1) begin : g
    logic [3:0] y;
    logic en;
    assign en = a[0];
    leaf named (.a, .k, .en, .y);
    assign z = y;
  end
endmodule
