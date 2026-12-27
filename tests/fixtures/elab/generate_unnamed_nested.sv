// @test: elab
// @desc: an unnamed block in another one is named apart from the signals of the module, and from those of the block around it
// @lrm: 27.6
// @top: top
module top (input logic genblk2, output logic y, z);
  wire genblk1;
  assign genblk1 = 1'b0;
  if (1) begin
    if (1) begin
      logic inner;
      assign inner = genblk1;
    end
  end
  for (genvar i = 0; i < 1; i++) begin
    logic genblk1;
    assign genblk1 = 1'b1;
    if (1) begin
      logic inner;
      assign inner = genblk1;
    end
  end
  assign y = genblk1, z = genblk2;
endmodule
