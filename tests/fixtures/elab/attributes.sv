// @test: elab
// @desc: attribute values are constants of the scope; of several with one name the last counts
// @lrm: 5.12
// @top: top
(* of_module = "yes" *)
module leaf (input logic i);
endmodule

module top #(parameter int W = 3) ((* pad = W *) input logic a);
  (* keep = 0 *) (* keep = W + 1 *) wire t = a;
  (* mark *) leaf u (.i(t));
endmodule
