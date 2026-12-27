// @test: elab
// @desc: a package and a module can have one name, whichever comes first, because package names are apart from module names
// @lrm: 26.3, 23.2
// @top: top
package first;
  localparam int W = 5;
endpackage

module first #(parameter int W = first::W) (output logic [W-1:0] y);
  assign y = '0;
endmodule

module second (output logic [second::W-1:0] y);
  import second::*;
  localparam int TWICE = 2 * W;
  assign y = '1;
endmodule

package second;
  localparam int W = 3;
endpackage

module top (output logic [4:0] a, output logic [2:0] b);
  first u_first (.y(a));
  second u_second (.y(b));
endmodule
