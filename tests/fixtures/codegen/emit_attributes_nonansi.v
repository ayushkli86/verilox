// @test: codegen
// @desc: normalized output keeps each attribute with what it was written for when ports move into the header
// @lrm: VLX-EMIT, 5.12, 23.2.2.1
(* first *)
module m (a, b, y, z);
  (* mark = "a" *) input a, b;
  (* pad *) output y;
  output z;
  (* keep *) reg y;
  (* wide *) wire t;
  (* driver *) assign t = a & b;
  (* clocked *) always @* y = t;
  assign z = ~t;
endmodule
