// @test: dataflow
// @desc: a combinational block that reads a variable before it assigns it gets the old value in a simulator, which is reported; a default first, a chain in a loop, a latch, nonblocking assignments and paths that exclude each other are not
// @lrm: VLX-DATAFLOW, 9.2, 9.4.2
// @top: top
// @expect: warning
// @diag: W-READ-FIRST
// @diag: W-LATCH-INFERRED
module top (
  input  logic a, b, s, input logic [3:0] w,
  output logic x, y, z, late, tail, held, nba, out, output logic [3:0] chain, sum, moved
);
  logic early, kept, next, last, only;
  always_comb begin
    early = ~b;
    x = a & early;
    y = a & late;
    late = ~b;
  end
  always @* begin
    sum = {3'b0, tail} + w;
    tail = ^w;
  end
  always_comb begin
    chain[0] = a;
    for (int i = 1; i < 4; i++) chain[i] = chain[i-1] & w[i];
  end
  always_comb begin
    if (s) kept = a;
    held = kept;
  end
  always @* begin
    nba <= last;
    last <= a;
  end
  always_comb begin
    next = b;
    if (s) next = a;
    z = next;
  end
  always_comb begin
    if (s) only = a;
    out = s ? only : 1'b0;
    if (!s) only = b;
  end
  always_comb begin
    moved[0] = a;
    moved[3:1] = moved[2:0];
  end
endmodule
