// @test: elab
// @desc: nonblocking assignments to automatic variables and arguments; static ones are fine
// @expect: error
// @diag: E-AUTOMATIC-NONBLOCKING
// @lrm: 6.21, 10.4.2
// @top: top
module top (input logic clk, d, output logic q, r, s);
  task automatic load(input logic x, output logic y);
    y <= x;
  endtask
  always_ff @(posedge clk) begin
    automatic logic t;
    t <= d;
    q <= t;
  end
  always_ff @(posedge clk) begin
    static logic t;
    t <= d;
    r <= t;
  end
  always_ff @(posedge clk) load(d, s);
endmodule
