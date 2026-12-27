// @test: dataflow
// @desc: arms of a case that leave a variable alone are no condition of its value, arms with a shared label still are
// @lrm: VLX-DATAFLOW, 12.5
// @top: top
// @expect: warning
// @diag: W-CASE-COVERED
module top (
  input logic clk, input logic [2:0] s, input logic [3:0] a, b, output logic [3:0] p, q, r, w
);
  always_ff @(posedge clk)
    case (s)
      0: p <= a;
      1, 2: q <= a;
      2, 3: q <= b;
      0, 4: p <= b;
      5: r <= a;
      default: r <= b;
    endcase
  always_comb begin
    w = a;
    casez (s)
      3'b1??: w = a;
      3'b11?: w = b;
      3'b001: w = ~b;
      default: ;
    endcase
  end
endmodule
