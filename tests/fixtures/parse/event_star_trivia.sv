// @test: parse
// @desc: white space and comments between the marks of @(*)
// @lrm: 9.4.2
module top(input a, output reg v, w, x, y);
  always @( *) v = a;
  always @(*
  ) w = a;
  always @(* /* all */ ) x = a;
  always @(/* all */*) y = a;
  (* keep *) wire k;
endmodule
