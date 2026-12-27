// @test: codegen
// @desc: a driver of a wired net that is z leaves it to the others; a value that is z in some bits gets a tristate cell for each part
// @lrm: VLX-RTLIL, 6.6, 11.4
// @top: top
module top (input logic a, b, c, d, e, input logic [1:0] m, n, output logic x, y, output wire [3:0] w,
            output wire p, q);
  wand r;
  wor s;
  assign r = a ? b : 1'bz;
  assign r = c ? d : 1'bz;
  assign s = a ? b : 1'bz;
  bufif1 g (s, d, c);
  assign x = r, y = s;
  assign w = e ? {2'bz, m} : {n, 2'bz};
  assign w = e ? {n, 2'bz} : {2'bz, m};
  assign {p, q} = {2{e ? a : 1'bz}};
endmodule
