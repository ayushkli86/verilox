// @test: dataflow
// @desc: run-time selects of elements of a named signed type extend with their sign, also in a state machine
// @lrm: VLX-DATAFLOW, 7.4.1, 11.8.1
// @top: top
module top (input logic clk, k, input logic [7:0] a, input logic [11:0] b,
            output logic [15:0] whole, element, member, inner, slice, unpacked,
            output logic negative, less);
  typedef logic signed [3:0] nib_t;
  typedef logic signed [1:0][3:0] whole_t;
  typedef struct packed {nib_t [1:0] v; whole_t w;} r_t;
  nib_t [1:0] n, s;
  r_t r;
  nib_t [1:0][1:0] q;
  nib_t [1:0] m [2];
  assign n = a;
  assign r = {b, a[3:0]};
  assign q = {b, a[7:4]};
  assign m = '{a, b[7:0]};
  assign whole = n;
  assign element = n[k];
  assign member = r.v[1] + r.w;
  assign inner = q[k][1];
  assign slice = n[1:1];
  assign unpacked = m[k][0];
  assign negative = n[1] < 0;
  assign less = n[k] < s[1];
  always_ff @(posedge clk) begin
    if (s[0] == -1) s[0] <= 0;
    else if (s[0] == 0) s[0] <= k ? 1 : -1;
    else if (s[0] == 1) s[0] <= -1;
    s[1] <= n[0] >>> 1;
  end
endmodule
