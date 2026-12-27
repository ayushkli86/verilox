// @test: dataflow
// @desc: a local that is narrower inside than declared keeps its zeros next to the iterations that do not set it
// @lrm: VLX-DATAFLOW, 11.8.2, 12.8
// @top: top
module top (input logic [3:0] a, input logic signed [2:0] c, output logic signed [7:0] y);
  always_comb begin
    y = c;
    for (int i = 0; i < 2; i++) begin
      if (a[i]) continue;
      begin
        logic signed [3:0] t;
        t = a[2] || a[3];
        y += t;
      end
    end
  end
endmodule
