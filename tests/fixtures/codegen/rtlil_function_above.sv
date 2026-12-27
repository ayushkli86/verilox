// @test: codegen
// @desc: a function or task that a module does not declare is found around its instance and above, another one for each place
// @lrm: VLX-RTLIL, 23.8, 23.8.1, 13.4
// @top: top
module leaf (input logic [3:0] a, output logic [3:0] y, z);
  localparam int W = width(2);
  logic [W-1:0] w;
  assign y = mix(a);
  always_comb split(a, z);
endmodule

module mid (input logic [3:0] a, output logic [3:0] y, z);
  if (1) begin : g
    function automatic logic [3:0] mix(input logic [3:0] x);
      return x + 4'd1;
    endfunction
    leaf u (.*);
  end
endmodule

module side (input logic [3:0] a, output logic [3:0] y, z);
  function automatic int width(input int n);
    return n + 5;
  endfunction
  leaf u (.*);
endmodule

module top (input logic [3:0] a, output logic [3:0] y0, z0, y1, z1, y2, z2);
  logic [3:0] k;
  assign k = ~a;
  function automatic int width(input int n);
    return n;
  endfunction
  function automatic logic [3:0] mix(input logic [3:0] x);
    return x ^ k;
  endfunction
  task automatic split(input logic [3:0] x, output logic [3:0] o);
    o = x & k;
  endtask
  mid m (.a, .y(y0), .z(z0));
  side s (.a, .y(y1), .z(z1));
  leaf l (.a, .y(y2), .z(z2));
endmodule
