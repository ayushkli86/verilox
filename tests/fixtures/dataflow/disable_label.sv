// @test: dataflow
// @desc: disable of the label in front of a block or loop ends it, as the name after begin does
// @lrm: VLX-DATAFLOW, 9.3.5, 9.6.2, 12.7.1
// @top: top
module top (input logic [3:0] a, b, input logic s, output logic [3:0] w, x, y);
  always_comb begin
    w = a;
    blk: begin
      if (s) disable blk;
      w = b;
    end
  end
  always_comb begin
    x = 0;
    search: for (int i = 0; i < 4; i++) begin
      if (s && i == 2) disable search;
      x[i] = a[i];
    end
  end
  always_comb begin
    y = 0;
    rows: for (int i = 0; i < 2; i++)
      for (int j = 0; j < 2; j++) begin
        if (a[2*i+j]) disable rows;
        y[2*i+j] = b[j];
      end
  end
endmodule
