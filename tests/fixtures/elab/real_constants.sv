// @test: elab
// @desc: real numbers in constants: comparisons, logical and conditional operators, math functions, constant functions and conversions to integers
// @lrm: 11.3, 11.4.4, 20.8, 6.24, 13.4.3
// @top: top
module top #(parameter real MHZ = 100.0, parameter int CLK = 50_000_000, BAUD = 115_200);
  if (MHZ > 50.0) begin : fast logic q; end
  else begin : slow logic q; end
  localparam bit GT = 0.3 > 0.2;
  localparam bit EQ = MHZ == 100;
  localparam bit AND = MHZ && !0.0;
  localparam int PICK = MHZ >= 99.5 ? 3 : 4;
  localparam real MIXED = (GT ? 1 : 2.5) / 2;               // 0.5: both branches are real
  localparam int DIV = $rtoi($ceil(real'(CLK) / BAUD));     // 435
  localparam int DIV2 = int'($floor(1.0 * CLK / BAUD));     // 434
  localparam int POW = $pow(2.0, 10.0);
  localparam int ROOT = $sqrt(144.0);
  localparam int LOG = int'($ln(64) / $ln(2));              // 6
  localparam int LOG10 = $log10(1000.0);
  localparam logic [63:0] BITS = $realtobits(1.5);
  localparam real BACK = $bitstoreal(BITS);
  localparam int UP = 2.5;                                  // 3: half goes away from zero
  localparam int DOWN = -2.5;                               // -3
  localparam int CUT = $rtoi(-2.7);                         // -2
  localparam longint LARGE = 1.0e18;
  localparam logic [99:0] LARGER = 1.0e25;
  localparam real FROM_X = 4'b1x0z;                         // 8: unknown bits count as 0
  localparam bit IN = MHZ inside {[99.5:100.5]};

  function automatic real half(real x);
    return x / 2;
  endfunction
  function automatic real sum(int n);
    sum = 0;
    for (int i = 0; i < n; i++) sum += 0.25;
  endfunction
  localparam real HALF = half(5);                           // 2.5
  localparam int SUM = sum(10);                             // 3
endmodule
