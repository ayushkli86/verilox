// @test: dataflow
// @desc: an operand of one bit in an index is extended to the width of the index before it is inverted, negated or subtracted
// @lrm: VLX-DATAFLOW, 11.6.1, 11.5.1
// @top: top
module top (
    input  logic       en,
    input  logic       up,
    input  logic       a,
    input  logic [7:0] q,
    output logic [7:0] inverted,
    output logic [7:0] negated,
    output logic [7:0] difference,
    output logic [7:0] either
);
  always_comb begin
    inverted = q;
    inverted[(~en) + 3'd2] = a;
    negated = q;
    negated[(-en) + 3'd2] = a;
    difference = q;
    difference[(en - up) + 3'd2] = a;
    either = q;
    either[(en | up) + 3'd2] = a;
  end
endmodule
