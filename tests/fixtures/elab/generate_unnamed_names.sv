// @test: elab
// @desc: the name of an unnamed block avoids the parameters of the header, genvars, enum constants, instances and blocks of its own scope, but not the names in other blocks
// @lrm: 27.6
// @top: top
module leaf;
endmodule

module top #(parameter int genblk1 = 0) ();
  genvar genblk2;
  if (1) begin
    logic a;
  end
  if (1) begin
    logic b;
    if (1) begin : genblk5
      logic c;
    end
  end
  if (0) begin : first
  end else if (0) begin : genblk4
  end else begin
    logic d;
  end
  if (1) begin
    logic e;
  end
  if (1) begin
    logic f;
  end
  if (1) begin
    logic g;
  end
  typedef enum logic {genblk3, OTHER} t;
  leaf genblk6 ();
endmodule
