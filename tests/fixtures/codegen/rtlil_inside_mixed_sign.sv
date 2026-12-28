// @test: codegen
// @desc: one unsigned value in the set makes inside unsigned for all others, down to their operands
// @lrm: VLX-RTLIL, 11.4.13, 11.8.1, 11.6.1
// @top: top
module top (input logic signed [4:0] a, d, input logic [5:0] b, input logic s, output logic w, x, y, z);
  assign w = a inside {s ? a : 40'sh5, b};
  assign x = a inside {a / d, b};
  assign y = a inside {a >>> 1, 6'd9};
  assign z = a inside {s ? a : 40'sh5, d};
endmodule
