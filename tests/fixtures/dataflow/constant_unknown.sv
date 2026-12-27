// @test: dataflow
// @desc: a constant that uses something that is not evaluated is reported, once for each expression; x written in the source and a branch not taken are not
// @lrm: VLX-DATAFLOW, 6.20, 13.4.3, 27.5
// @top: top
// @expect: warning
// @diag: W-CONST-UNKNOWN
module top (output logic [7:0] y);
  localparam int A = ($typename(int) == "int") + 1;
  localparam time T = 10ns;
  if ($sformatf("%0d", A) == "2") begin : g logic q; end
  function automatic int f(int n);
    if (n > 3) return $sformatf("%0d", n) == "4";
    return n;
  endfunction
  localparam int F3 = f(3);
  localparam int F4 = f(4);
  localparam int AGAIN = A + F4;
  localparam logic [3:0] X = 'x;
  localparam int FROM_X = X;
  localparam int NOT_TAKEN = F3 == 3 ? 7 : $typename(int) == "int";
  localparam bit NOT_NEEDED = F3 != 3 && $typename(int) == "int";
  assign y = FROM_X + NOT_TAKEN + NOT_NEEDED;
endmodule
