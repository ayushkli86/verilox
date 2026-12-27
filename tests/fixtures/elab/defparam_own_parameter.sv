// @test: elab
// @desc: defparam of a parameter of the module it is in, by its name and with the name of the module, before what depends on it and over the values of the instances
// @expect: warning
// @diag: W-DEFPARAM
// @lrm: 23.10.1, 23.8
// @top: top
module own #(parameter int W = 1, parameter int D = W + 1) (output logic [D-1:0] q);
  localparam int L = W * 2;
  defparam W = 4;
  assign q = L[D-1:0];
endmodule

module body;
  parameter int N = 1;
  localparam int K = N + 4;
  parameter int M = N;
  defparam body.M = K;
  logic [M-1:0] q;
endmodule

module store;
  parameter int N = 1;
  body store ();
  defparam store.N = 7;
endmodule

module top (output logic [4:0] a, b);
  own u (.q(a));
  own #(.W(2)) v (.q(b));
  body x ();
  store y ();
endmodule
