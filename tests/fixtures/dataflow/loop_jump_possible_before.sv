// @test: dataflow
// @desc: a jump inside a loop ends it also when the same jump was possible before the loop
// @lrm: VLX-DATAFLOW, 9.6.2, 12.8, 13.3
// @top: top
module top (input logic en, input logic [1:0] m, output logic [1:0] c, r);
  integer i;
  task automatic count(input logic en, input logic [1:0] m, output logic [1:0] r);
    r = 0;
    if (!en) return;
    for (int k = 0; k < 2; k++) if (m[k]) return; else r = 2'(k + 1);
  endtask
  always_comb begin : search
    c = 0;
    if (!en) disable search;
    for (i = 0; i < 2; i = i + 1) if (m[i]) disable search; else c = c + 1;
  end
  always_comb count(en, m, r);
endmodule
