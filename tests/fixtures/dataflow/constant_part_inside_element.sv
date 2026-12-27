// @test: dataflow
// @desc: a part select partly outside a packed element does not write the element next to it, in a constant function as in a process
// @lrm: 11.5.1, 7.4.6, 13.4.3
// @top: top
module top (output logic [1:0][3:0] constant, process);
  function automatic logic [1:0][3:0] rows(int n);
    logic [1:0][3:0] m = 8'hae;
    m[0][n+:2] = 2'b10;
    return m;
  endfunction
  localparam logic [7:0] ROWS = rows(3);
  assign constant = ROWS;
  int n;
  always_comb begin
    n = 3;
    process = 8'hae;
    process[0][n+:2] = 2'b10;
  end
endmodule
