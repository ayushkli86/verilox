// @test: codegen
// @desc: a signed sum in braces has the values of its own width, as an index and in a comparison
// @lrm: VLX-RTLIL, 11.4.12, 11.8.1
// @top: top
module top (input logic signed [1:0] s, input logic a, output logic [7:0] y, output logic z);
  always_comb begin
    y = 8'd0;
    y[{s + 3'sd1}] = a;
  end
  assign z = {s + 5'sd0} == 5'd31;
endmodule
