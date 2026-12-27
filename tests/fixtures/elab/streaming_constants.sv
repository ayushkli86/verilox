// @test: elab
// @desc: streaming concatenations in constants, also of arrays and strings, into a wider target and into an array, and casts between an array and a vector
// @lrm: 11.4.14, 6.24, 7.4
// @top: top
module top;
  typedef logic [7:0] bytes_t [4];
  typedef logic [31:0] word_t;
  localparam logic [31:0] W = 32'h11223344;
  localparam bytes_t B = '{8'd1, 8'd2, 8'd3, 8'd4};
  localparam string S = "abc";
  localparam logic [31:0] BYTES = {<<8{W}};                      // 44332211
  localparam logic [31:0] BITS = {<<{W}};
  localparam logic [31:0] UNEVEN = {<<7{W}};
  localparam logic [31:0] SAME = {>>{8'h11, 8'h22, 16'h3344}};
  localparam logic [31:0] NESTED = {<<4{{<<8{W}}}};
  localparam logic [39:0] LEFT = {<<8{W}};                       // 4433221100
  localparam logic [31:0] ARRAY = {<<byte{B}};                   // 04030201
  localparam logic [23:0] TEXT = {<<8{S}};                       // cba
  localparam bytes_t SPREAD = {<<8{W}};
  localparam bytes_t FROM = bytes_t'(W);
  localparam word_t BACK = word_t'(B);
  localparam logic [15:0] TAIL [2] = '{16'h0304, 16'h0506};
  localparam logic [15:0] ONE [1] = TAIL[1:1];
  if (BYTES == 32'h44332211) begin : good logic q; end
  else begin : bad logic q; end
endmodule
