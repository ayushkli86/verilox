// @test: elab
// @desc: $countbits, the other bit vector functions and the dimension queries in constants, also on unpacked arrays
// @lrm: 20.9, 20.6
// @top: top
module top;
  localparam logic [7:0] T [4] = '{8'd1, 8'd2, 8'd3, 8'd4};
  localparam logic [1:0][3:0] P = 8'h0f;
  localparam int ONES = $countbits(8'b1x0z_1100, '1);         // 3
  localparam int ZEROS = $countbits(8'b1x0z_1100, 1'b0);      // 3
  localparam int UNKNOWN = $countbits(8'b1x0z_1100, 'x, 'z);  // 2
  localparam int KNOWN = $countbits(8'b1x0z_1100, 0, 1);      // 6
  localparam int ALL = $countones(T);              // 5
  localparam bit HOT = $onehot(T);                 // 0
  localparam bit HAS_X = $isunknown(8'b1x0z_1100);            // 1
  localparam int DIMS = $dimensions(T);            // 2
  localparam int UNPACKED = $unpacked_dimensions(T);
  localparam int PACKED = $dimensions(P);          // 2
  localparam int WORD = $dimensions(int);          // 1
  localparam int BIT = $dimensions(logic);         // 0
endmodule
