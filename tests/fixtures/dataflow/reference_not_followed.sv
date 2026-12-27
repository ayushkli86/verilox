// @test: dataflow
// @desc: elements of an array are exchanged by reference; a call that may reach an element in a second way is reported
// @lrm: VLX-DATAFLOW, 13.5.2
// @top: top
// @expect: warning
// @diag: W-UNFOLLOWED
module top (input logic [3:0] a, b, input logic s, output logic [3:0] y, z);
  logic [3:0] m [2], n [2];
  function automatic void swap(ref logic [3:0] p, q);
    logic [3:0] t;
    t = p;
    p = q;
    q = t;
  endfunction
  always_comb begin
    m[0] = a;
    m[1] = b;
    swap(m[0], m[1]);
    y = m[0];
    n[0] = a;
    n[1] = b;
    swap(n[s], n[1]);
    z = n[1];
  end
endmodule
