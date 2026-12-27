// @test: dataflow
// @desc: a static variable of a block that is read before it is assigned, or assigned with '<=', is a register or latch of its own; an automatic one starts unknown
// @expect: warning
// @diag: W-LATCH-INFERRED
// @lrm: VLX-DATAFLOW, 6.21, 9.3.4, 10.4.2
// @top: top
module top (input logic clk, rst, a, input logic [3:0] d,
            output logic [3:0] total, late, held, open, last);
  always_ff @(posedge clk) begin : counter
    logic [3:0] sum;
    if (rst) sum = 0;
    else sum = sum + d;
    total <= ~sum;
  end
  always_ff @(posedge clk) begin
    static logic [3:0] stage = 4'd9;
    stage <= d;
    late <= stage;
  end
  always_comb begin
    logic [3:0] k;
    if (a) k = d;
    held = k;
  end
  always_comb begin
    automatic logic [3:0] k;
    if (a) k = d;
    open = k;
  end
  always_comb begin
    last = 0;
    for (int i = 0; i < 4; i++) begin
      logic [3:0] t;
      if (!d[i]) continue;
      t = {4{a}};
      last[i] = t[i];
    end
  end
endmodule
