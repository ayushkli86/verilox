// @test: codegen
// @desc: elaborated output writes parameters of unpacked structure and array types
// @lrm: VLX-EMIT, 7.2, 7.4, 10.9
// @top: top
package p;
  typedef enum logic [1:0] {A, B, C} e_t;
  typedef e_t pair_t [2];
endpackage
module leaf #(parameter p::pair_t E = '{p::A, p::B}) (output logic [1:0] y);
  assign y = E[1];
endmodule
module top (output logic [3:0] x, y, output logic [1:0] z);
  typedef struct {logic [3:0] a [2]; p::e_t b; struct packed {logic c, d;} s;} u_t;
  localparam u_t K = '{'{1, 2}, p::C, '{1, 0}};
  localparam u_t L [2] = '{K, '{b: p::B, default: 1}};
  localparam p::e_t M [2][2] = '{'{p::A, p::B}, '{p::C, p::A}};
  assign x = K.a[1] + K.b + L[1].s;
  for (genvar i = 0; i < 2; i++) begin : g
    localparam u_t G = '{'{i, 2}, p::B, 0};
    assign y[2 * i +: 2] = G.a[0] ^ M[i][1];
  end
  leaf #(.E('{p::B, p::C})) u (.y(z));
endmodule
