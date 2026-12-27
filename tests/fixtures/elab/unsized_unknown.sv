// @test: elab
// @desc: an unsized literal that starts with x or z takes the width of its context with that bit, a sized one is extended with zeros
// @lrm: 5.7.1, 11.6.1
// @top: top
module top;
  localparam logic [39:0] HZ = 'hz;                 // 40 z bits
  localparam logic [39:0] DX = 'dx;                 // 40 x bits
  localparam logic [71:0] WIDE = 'bx;               // 72 x bits
  localparam bit TAIL = 'hx3 === {36'hx_xxxx_xxxx, 4'h3};      // 1
  localparam bit SIZED = 32'hz === {8'h00, 32'hzzzz_zzzz};      // 1
  localparam bit ZERO_FIRST = 'h0z === {36'h0, 4'hz};           // 1
  localparam logic [39:0] CHOSEN = HZ === 'hz ? 'hz : 40'd0;
  localparam logic [39:0] MASKED = 'hx & 40'h0;     // 0
  localparam int OWN = $bits('hz);                  // 32
  localparam logic [39:0] KNOWN = 'h80000000;       // zeros above bit 31
  localparam logic [8:0] MINUS = 40'('sh80000000) >> 31;  // ones
endmodule
