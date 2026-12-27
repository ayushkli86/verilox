// @test: dataflow
// @desc: a loop that breaks or returns at the first set bit reads as the chain of conditions that a descending loop gives
// @lrm: VLX-DATAFLOW, 12.8
// @top: top
module top (input logic clk, rst_n, input logic [3:0] v, output logic [2:0] w, x, y, z, q);
  function automatic logic [2:0] first(input logic [3:0] v);
    for (int i = 0; i < 4; i++) if (v[i]) return 3'(i);
    return 3'd4;
  endfunction
  assign x = first(v);
  always_comb begin
    w = 3'd4;
    for (int i = 3; i >= 0; i--) if (v[i]) w = 3'(i);
  end
  always_comb begin
    y = 3'd4;
    for (int i = 0; i < 4; i++) if (v[i]) begin y = 3'(i); break; end
  end
  always_comb begin
    int i;
    for (i = 0; i < 4; i++) if (v[i]) break;
    z = 3'(i);
  end
  always_ff @(posedge clk or negedge rst_n)
    if (!rst_n) q <= '0;
    else for (int i = 0; i < 4; i++) if (v[i]) begin q <= 3'(i + 4); break; end
endmodule
