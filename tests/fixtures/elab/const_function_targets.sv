// @test: elab
// @desc: targets in constant functions: streams, nested concatenations, slices and elements of any type, and selects partly outside a variable
// @lrm: 13.4.3, 11.4.14.3, 7.4, 11.5.1
// @top: top
module top;
  function automatic logic [15:0] swap(logic [15:0] x);
    logic [7:0] hi, lo [1];
    {<<8{hi, lo}} = x;
    return {hi, lo[0]};
  endfunction
  function automatic logic [7:0] parts(logic [7:0] x);
    logic [2:0] a, b;
    logic c;
    {{a, c}, b} = x[6:0];
    {<<{x}} = {b, c, a, 1'b0};
    return x;
  endfunction
  function automatic int slices(int n);
    int a [4];
    a[0:1] = '{1, 2};
    a[2:3] = a[0:1];
    a[1+:2] = '{n, 6};
    a[3:4] = '{7, 8};
    return a[0] * 1000 + a[1] * 100 + a[2] * 10 + a[3];
  endfunction
  function automatic string names(int n);
    string s [2];
    s[0] = "ab";
    s[n] = {s[0], "c"};
    return s[1];
  endfunction
  function automatic logic [7:0] ends(int n);
    logic [7:0] v = 0;
    bit [7:0] known = 0;
    v[9:6] = 4'b1111;
    v[1-:4] = 4'b0110;
    known[3:0] = 4'b1x1x;
    return v | known << 2;
  endfunction
  localparam logic [15:0] SWAP = swap(16'h1234);
  localparam logic [7:0] PARTS = parts(8'h5b);
  localparam int SLICES = slices(5);  // 1567
  localparam string NAMES = names(1);
  localparam logic [7:0] ENDS = ends(0);
endmodule
