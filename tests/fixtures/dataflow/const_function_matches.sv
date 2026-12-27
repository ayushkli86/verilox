// @test: dataflow
// @desc: case matches and if matches in constant functions, with pattern variables, nested patterns and a guard
// @lrm: VLX-DATAFLOW, 12.6, 13.4.3
// @top: top
module top (output int a, b, c, d);
  typedef union tagged {logic [7:0] num; struct {logic [3:0] hi, lo;} pair;} u_t;
  function automatic int find(u_t u);
    case (u) matches
      tagged num .v &&& v > 100: return 1;
      tagged num .v: return v;
      tagged pair '{.h, 4'd2}: return 200 + h;
      default: return 2;
    endcase
  endfunction
  function automatic int test(logic [7:0] n);
    u_t u = tagged num (n);
    if (u matches tagged pair .p) return p.hi;
    if (u matches tagged num .v &&& v[0]) begin n = v + 1; return n; end
    return 0;
  endfunction
  localparam int A = find(tagged num (8'd60));
  localparam int B = find(tagged num (8'd160));
  localparam int C = find(tagged pair ('{hi: 3, lo: 2}));
  assign a = A;
  assign b = B;
  assign c = C;
  assign d = test(8'd7);
endmodule
