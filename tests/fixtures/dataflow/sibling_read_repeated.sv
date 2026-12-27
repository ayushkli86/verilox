// @test: dataflow
// @desc: every instance of a module has its drivers when a module two levels below reads an instance declared further on
// @lrm: VLX-DATAFLOW, 23.8
// @top: top
module leaf (input logic a, output logic y);
  assign y = a ^ beside.v;
endmodule

module mid (input logic a, output logic y);
  leaf u (.a(a), .y(y));
endmodule

module peer (input logic a);
  logic v;
  assign v = ~a;
endmodule

module near (input logic a, output logic y);
  mid m (.a(a), .y(y));
  peer beside (.a(a));
endmodule

module top (input logic a, output logic y, z);
  near n0 (.a(a), .y(y));
  near n1 (.a(y), .y(z));
endmodule
