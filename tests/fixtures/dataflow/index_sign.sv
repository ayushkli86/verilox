// @test: dataflow
// @desc: an index has the sign of its own expression: that of a formal, not of the actual, and that of a signed variable below 0
// @lrm: VLX-DATAFLOW, 11.5.1, 13.5, 6.24
// @top: index_sign
module index_sign (
  input  logic        [7:0]  a,
  input  logic        [3:-4] b,
  input  logic signed [2:0]  i,
  output logic        [7:0]  from_function,
  output logic               from_variable, below, run_time
);
  function automatic logic pick(input logic [2:0] k);
    return a[k];
  endfunction
  for (genvar g = 0; g < 8; g++) begin : bits
    assign from_function[g] = pick(3'(g));
  end
  always_comb begin
    logic [2:0] k;
    k = 3'sb110;
    from_variable = a[k];
  end
  assign below = b[3'sb110];
  assign run_time = b[i];
endmodule
