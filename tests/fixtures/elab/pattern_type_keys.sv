// @test: elab
// @desc: type keys in assignment patterns
// @lrm: 10.9.1, 10.9.2
// @top: top
module top ();
  typedef logic [3:0] nib_t;
  typedef logic signed [7:0] sb_t;
  typedef struct packed {nib_t a; int b; nib_t c; logic d;} s_t;
  typedef struct packed {s_t s; nib_t [1:0] n; sb_t e;} o_t;
  typedef struct packed {logic [3:0][7:0] bytes; logic [7:0] one; logic nib_t;} v_t;
  localparam s_t TYPED = '{nib_t: 5, default: 1};
  localparam s_t NAMED = '{int: 7, nib_t: 5, a: 2, default: '1};
  localparam s_t LAST = '{nib_t: 5, nib_t: 6, default: 0};
  localparam o_t NESTED = '{nib_t: 9, default: 1};
  localparam o_t MIXED = '{s: '{default: 0}, int: 3, default: 2};
  localparam o_t SIGNED = '{int: 4, sb_t: -1, default: 0};
  localparam int INDEXED [3] = '{int: 4, 1: 9};
  localparam nib_t ARRAY [2][2] = '{nib_t: 4, default: 1};
  localparam s_t WHOLE [2] = '{s_t: '{1, 2, 3, 1}, default: 0};
  localparam logic [1:0][3:0] PACKED = '{nib_t: 5};
  localparam v_t VECTORS = '{nib_t: 0, default: 1};
endmodule
