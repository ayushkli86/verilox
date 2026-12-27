// @test: codegen
// @desc: a stream fills a wider port, argument or function result from the left
// @lrm: VLX-RTLIL, 11.4.14.1
// @top: top
module sub (input logic [11:0] a, output logic [11:0] y);
  assign y = a;
endmodule
module top (input logic [7:0] a, output logic [11:0] x, y, z);
  function automatic logic [11:0] back(logic [7:0] v);
    return {>>{v}};
  endfunction
  function automatic logic [11:0] same(logic [11:0] v);
    return v;
  endfunction
  sub u (.a({>>{a}}), .y(x));
  assign y = back(a), z = same({<<4{a}});
endmodule
