// @test: codegen
// @desc: elaborated output keeps the attributes of modules, ports, signals, memories, instances and procedures, their values computed
// @lrm: VLX-EMIT, 5.12, 27.4
// @top: top
typedef logic [1:0] pair_t;
(* leaf_mark *)
module leaf (input logic i, output logic o);
  assign o = ~i;
endmodule

(* keep_hierarchy = "yes" *) (* version = 2 + 1 *)
module top #(parameter int DEPTH = 4) (
    input logic clk, (* cxxrtl_edge = "p" *) input logic d,
    output logic q, output pair_t s, output logic [7:0] m
);
  (* keep *) logic a;
  (* ram_style = "block", depth = DEPTH, mask = 8'b1x0z *) logic [7:0] mem [DEPTH];
  (* keep_hierarchy = "no" *) leaf u (.i(d), .o(a));
  for (genvar i = 0; i < 2; i++) begin : g
    (* index = i *) logic t;
    (* index = i, name = "a  b" *) leaf v (.i(a), .o(t));
    assign s[i] = t;
  end
  (* first *) always_ff @(posedge clk) begin
    q <= a;
    mem[{a, d}] <= {8{d}};
  end
  assign m = mem[0];
endmodule
