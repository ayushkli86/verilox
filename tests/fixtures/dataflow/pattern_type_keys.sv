// @test: dataflow
// @desc: type keys and defaults in assignment patterns with signals as values
// @lrm: VLX-DATAFLOW, 10.9.1, 10.9.2
// @top: top
module top (input logic [3:0] a, b, input logic s, output logic [16:0] y, z, w,
            output logic [31:0] v);
  typedef logic [3:0] nib_t;
  typedef struct packed {nib_t h; logic [1:0] c; logic f; nib_t [1:0] n; logic [1:0] e;} s_t;
  s_t k [2];
  assign y = s_t'{nib_t: a, default: s};
  assign z = s_t'{h: b, nib_t: a, logic: s, default: 1};
  assign w = s_t'{f: 0, default: a[1:0]};
  assign k = '{s_t: '{default: b[0]}, 1: '{nib_t: b, default: 0}};
  assign v = k[0] ^ k[1];
endmodule
