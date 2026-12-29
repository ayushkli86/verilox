// @test: codegen
// @desc: cells and nets with connections wider and narrower than their ports, signed ones, ascending ranges, constants, open bits and an inout port
// @expect: warning
// @diag: W-PORT-WIDTH
// @lrm: VLX-NETLIST, 23.3.3, 5.6.1
// @top: top
module sub (input [7:0] wide, output [2:0] narrow, inout pad);
  assign narrow = wide[2:0];
endmodule

module top (input signed [3:0] s, input [0:3] up, inout pad, output [7:0] y);
  wire \a.b ;
  wire [5:0] w;
  sub by_name (.wide(s), .narrow(w), .pad(pad));
  sub ends (.wide({up[1:2], 2'b01, {2{up[3]}}}), .narrow({y[6], y[4]}), .pad());
  sub open_ports (.wide(8'hx5), .narrow(), .pad(\a.b ));
  assign {y[7], y[3:0]} = {\a.b , up};
  assign y[5] = w[0];
endmodule
