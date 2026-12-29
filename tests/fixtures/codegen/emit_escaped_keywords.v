// @test: codegen
// @desc: names that are keywords stay escaped in declarations, references, instances and ports
// @lrm: VLX-EMIT, 5.6.1, 5.6.2
// @top: top
module sub (input \input , output \output );
  assign \output = ~\input ;
endmodule

module top (input a, output [1:0] \logic );
  wire \begin ;
  reg [1:0] \case ;
  sub \wire (.\input (a), .\output (\begin ));
  always @* \case = {\begin , a};
  assign \logic = \case ;
endmodule
