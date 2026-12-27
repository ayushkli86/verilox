// @test: parse
// @desc: attributes have names and constant values; several share one pair of parentheses
// @lrm: 5.12
(* top, version = 2 + 1, name = "a, b" *) (* other *)
module m ((* pad *) input logic a);
  (* keep = "true", \odd-name , list = {2'b01, 1'b1} *) logic t;
endmodule
