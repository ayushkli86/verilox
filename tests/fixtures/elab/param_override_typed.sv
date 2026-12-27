// @test: elab
// @desc: a parameter override is evaluated at the type of the parameter
// @lrm: 23.10.2, 23.10.1, 10.9, 6.20.2
// @expect: warning
// @diag: W-DEFPARAM
// @top: top
package p;
  typedef struct packed {logic [7:0] w; logic en;} cfg_t;
  localparam cfg_t DEF = '{w: 8, en: 1};
endpackage
module leaf #(parameter p::cfg_t C = p::DEF, parameter int A [2] = '{1, 2}) ();
  logic [C.w-1:0] q;
  localparam int S = A[0] + A[1];
endmodule
module mid #(parameter int A [2] = '{1, 2}) ();
  leaf #(.A(A)) u ();
endmodule
module num #(parameter logic [7:0] P = 1, parameter W = 4, parameter logic [W-1:0] D = 0,
             parameter bit [3:0][7:0] B = 0) ();
endmodule
module top ();
  leaf #(.C('{w: 4, en: 0})) by_name ();
  leaf #(.C('{default: 1}), .A({5, 6})) by_default ();
  leaf #(p::DEF, '{9, 9}) by_position ();
  mid #(.A('{3, 4})) passed ();
  num #(.P('1), .W('1 - 32'hfffffff0)) fill ();
  num #(.P(4'd15 + 4'd1), .W(6), .D(~4'd1)) wide ();
  num #(.P(-4'sd1), .B('{8'd1, 8'd2, 8'd3, 8'd4}), .D('1)) packed_array ();
  for (genvar i = 0; i < 4; i++) begin : g
    num #(.P(i / 2 + 4'd1)) same ();
  end
  num older ();
  defparam older.P = '1;
endmodule
