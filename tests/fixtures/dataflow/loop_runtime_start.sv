// @test: dataflow
// @desc: a loop that starts at a signal goes through all values it can have, up or down, and leaves its variable where it ends
// @lrm: VLX-DATAFLOW, 12.7.1, 9.6.2
// @top: top
module top (input logic [1:0] first, input logic [3:0] req, output logic [3:0] mask, grant,
            output int last);
  always_comb begin
    mask = 0;
    for (int i = first; i < 4; i++) mask[i] = 1;
  end
  always_comb begin : arbiter
    grant = 0;
    for (int i = first; i < 4; i++) if (req[i]) begin grant[i] = 1; disable arbiter; end
    for (int i = 0; i < first; i++) if (req[i]) begin grant[i] = 1; disable arbiter; end
  end
  integer n;
  always_comb begin
    for (n = first; n > 0 && !req[n]; n = n - 1);
    last = n;
  end
endmodule
