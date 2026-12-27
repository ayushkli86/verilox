// @test: elab
// @desc: an unpacked array in the set of a constant inside stands for its elements at every depth, also a slice of one
// @lrm: 11.4.13, 12.5.4, 13.4.3
// @top: top
module top;
  localparam int A [3] = '{1, 2, 3};
  localparam logic [3:0] M [2][2] = '{'{4'd1, 4'd2}, '{4'd3, 4'b1x00}};
  localparam logic signed [8:0] N [2] = '{-9'sd1, 9'sd5};
  localparam bit HAS2 = 2 inside {A};       // 1
  localparam bit HAS5 = 5 inside {A};       // 0
  localparam bit ALSO = 5 inside {A, 5};    // 1
  localparam bit PART = 1 inside {A[1:2]};  // 0: elements 1 and 2 only
  localparam bit WILD = 4'd12 inside {M};   // 1: 4'b1x00 matches 12 and 8
  localparam bit ROW = 4'd12 inside {M[0]}; // 0
  localparam bit SIGN = -1 inside {N};      // 1: elements are extended with their sign

  function automatic int kind(int v);
    case (v) inside
      A: return 1;
      [4:9], 20: return 2;
      default: return 0;
    endcase
  endfunction
  localparam int K3 = kind(3);              // 1
  localparam int K4 = kind(4);              // 2
  localparam int K10 = kind(10);            // 0
endmodule
