// @test: elab
// @desc: a replication count is not negative or unknown, and 0 only in a concatenation, in constants and in assignments; code that parameters turn off is not checked
// @lrm: 11.4.12.1
// @top: top
// @expect: error
// @diag: E-REPLICATION-COUNT
module top #(parameter int W = 8) (input logic [7:0] a, output logic [7:0] y1, y2, y3, y4, y5);
  localparam logic [7:0] NONE = {(W - 8){1'b1}};
  localparam logic [7:0] SOME = {{(W - 8){1'b1}}, 4'd5};
  assign y1 = {(W - 8){1'b0}} >>> 1;
  assign y2 = {{(W - 8){1'b0}}, a};
  assign y3 = {(W - 9){a[0]}};
  assign y4 = {2'bx1{a[0]}};
  if (W > 8) begin : g
    assign y5 = {(W - 8){1'b0}};
  end else begin : h
    assign y5 = W > 8 ? {(W - 8){1'b0}} : a;
  end
endmodule
