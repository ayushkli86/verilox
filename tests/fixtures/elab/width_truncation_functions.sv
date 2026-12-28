// @test: elab
// @desc: a value that a called function or task cuts off warns in an assignment, a return and an initial value
// @lrm: VLX-LINT, 13.3, 13.4, 13.4.1
// @top: top
// @expect: warning
// @diag: W-WIDTH-TRUNC
module top (input logic [7:0] a, output logic [7:0] x, y, z, output logic [3:0] n);
  function automatic [7:0] sum(input [15:0] k);
    sum = k + 16'd1;
  endfunction
  function automatic logic [7:0] pick(input logic [7:0] v);
    logic [3:0] low = v;
    if (v[7]) return {v, low};
    return v;
  endfunction
  function automatic logic [3:0] next(input int i);
    next = i + 1;
  endfunction
  task automatic nibble(input logic [7:0] v, output logic [3:0] r);
    r = v;
  endtask
  localparam logic [3:0] K = next(2);
  assign x = sum({a, a});
  assign y = pick(a);
  assign z = K;
  always_comb nibble(a, n);
endmodule
