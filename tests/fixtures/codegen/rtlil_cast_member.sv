// @test: codegen
// @desc: rtlil of a member of a value cast to a structure
// @lrm: VLX-RTLIL, 6.24.1, 7.2
// @top: top
module top (input logic [15:0] raw, input logic signed [6:0] narrow,
            input logic [2:0] k, output logic [7:0] member, nested, extended, sum,
            output logic [3:0] part, output logic bit_k, output logic [15:0] sign);
  typedef logic signed [3:0] nib_t;
  typedef struct packed {logic [7:0] hi, lo;} f_t;
  typedef struct packed {f_t f; nib_t [1:0] n;} g_t;
  assign member = f_t'(raw).hi;
  assign part = f_t'(raw).lo[6:3];
  assign nested = g_t'({raw, k, 5'd1}).f.lo;
  assign bit_k = f_t'(raw).hi[k];
  assign sign = g_t'({raw, narrow, 1'b0}).n[1];
  assign extended = f_t'(narrow).hi;
  assign sum = f_t'(raw + 16'd1).hi + f_t'(raw).lo;
endmodule
