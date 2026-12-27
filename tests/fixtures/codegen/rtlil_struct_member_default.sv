// @test: codegen
// @desc: rtlil starts a register with the defaults of its members
// @lrm: VLX-RTLIL, 7.2.2
// @top: top
module top (input logic clk, input logic [3:0] d, output logic [3:0] q, r, y);
  typedef struct {logic [3:0] a = 4'd5; logic [3:0] b;} s_t;
  s_t v;
  s_t never;
  always_ff @(posedge clk) begin
    v.a <= d;
    v.b <= v.a;
  end
  assign q = v.a;
  assign r = v.b;
  assign y = never.a;
endmodule
