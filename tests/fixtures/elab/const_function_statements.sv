// @test: elab
// @desc: constant functions run labeled statements, leave a block with disable, take the else branch for an unknown condition and have parameters and types of their own
// @lrm: 13.4.3, 9.6, 12.4, 6.20
// @top: top
module top;
  function integer width(input integer value);
    begin : search
      integer i;
      width = 32;
      for (i = 0; i < 32; i = i + 1)
        if ((1 << i) > value) begin
          width = i;
          disable search;
        end
    end
  endfunction
  function automatic int labeled(int n);
    first: if (n > 2) return 20;
    second: begin n = n + 1; end
    return n;
  endfunction
  function automatic int branch(logic c);
    if (c) return 1;
    else return 2;
  endfunction
  function automatic int own(int n);
    localparam int SCALE [2] = '{3, 5};
    localparam signed OFFSET = 3'b111;
    typedef logic [3:0] nibble_t;
    nibble_t low = nibble_t'(n);
    return low * SCALE[1] + OFFSET;
  endfunction
  localparam int W = width(200);     // 8
  localparam int F = labeled(5);     // 20
  localparam int S = labeled(1);     // 2
  localparam int X = branch(1'bx);   // 2
  localparam int O = own(18);        // 9
endmodule
