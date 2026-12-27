// @test: dataflow
// @desc: a module and a package that are defined twice are reported and the last definition is used
// @expect: warning
// @diag: W-MODULE-REDEFINED
// @lrm: VLX-ELAB, 23.2, 26
// @top: top
package p;
  localparam logic [3:0] K = 4'd1;
endpackage

module leaf (output logic y);
  assign y = 1'b0;
endmodule

module leaf (output logic y);
  assign y = 1'b1;
endmodule

package p;
  localparam logic [3:0] K = 4'd2;
endpackage

module top (output logic y, output logic [3:0] k);
  leaf u (.y);
  assign k = p::K;
endmodule
