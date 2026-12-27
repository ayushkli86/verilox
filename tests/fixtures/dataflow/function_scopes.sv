// @test: dataflow
// @desc: functions and tasks use the names of the generate block or interface instance they are called in, not those of the first one
// @lrm: VLX-DATAFLOW, 13.3, 13.4, 25.3, 27.4
// @top: top
interface bus;
  logic [3:0] d, e;
  function automatic logic [3:0] plus(input logic [3:0] k);
    return d + k;
  endfunction
  task automatic send(input logic [3:0] x);
    e = x;
  endtask
endinterface
module top (input logic [3:0] a, b, output logic [2:0][3:0] scaled, output logic [3:0] y, z, w, output logic [7:0] sent);
  bus first (), second ();
  assign first.d = a;
  assign second.d = b;
  assign y = first.plus(1);
  assign z = second.plus(1);
  always_comb first.send(~a);
  always_comb second.send(~b);
  assign sent = {first.e, second.e};
  for (genvar g = 0; g < 3; g++) begin : lane
    function automatic logic [3:0] shift(input logic [3:0] x);
      return x << g;
    endfunction
    assign scaled[g] = shift(a);
  end
  function automatic logic [3:0] shift(input logic [3:0] x);
    return ~x;
  endfunction
  assign w = shift(b);
endmodule
