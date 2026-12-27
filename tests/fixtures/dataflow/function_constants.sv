// @test: dataflow
// @desc: fixed inputs settle what a function returns, and constant arguments are computed with their sign
// @lrm: VLX-DATAFLOW, 11.8.1, 13.4
// @top: top
// @expect: ok
// @constant: top.mode=2
module top (input logic [1:0] mode, input logic [7:0] a, b, input logic signed [7:0] s,
            output logic [7:0] y, shifted, clamped);
  function automatic logic [7:0] alu(input logic [1:0] op, input logic [7:0] x, z);
    case (op)
      2'd0: return x + z;
      2'd1: return x - z;
      2'd2: return x & z;
      default: return x;
    endcase
  endfunction
  function automatic int size(input int k);
    return k < 0 ? -k : k;
  endfunction
  function automatic logic signed [7:0] clamp(input logic signed [7:0] x, input int low);
    if (x < low) return 8'(low);
    return x;
  endfunction
  assign y = alu(mode, a, b);
  assign shifted = a >> size(-2);
  assign clamped = clamp(s, -5);
endmodule
