// @test: codegen
// @desc: a recursive function ends where a constant operand of ?:, && or || decides the result
// @lrm: VLX-RTLIL, 11.3.5, 11.4.7, 11.4.11, 13.4.2
// @top: top
module top (input logic [3:0] a, output logic [3:0] y, output logic p, q);
  function automatic logic [3:0] add(input logic [3:0] n, input int k);
    return k == 0 ? n : add(n + 1, k - 1);
  endfunction
  function automatic logic odd(input logic [3:0] n, input int k);
    return k > 0 && (n[0] ^ odd(n >> 1, k - 1));
  endfunction
  function automatic logic all(input logic [3:0] n, input int k);
    return k == 0 || (n[0] & all(n >> 1, k - 1));
  endfunction
  assign y = add(a, 3);
  assign p = odd(a, 4);
  assign q = all(a, 4);
endmodule
