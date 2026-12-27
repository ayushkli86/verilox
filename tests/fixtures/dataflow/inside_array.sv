// @test: dataflow
// @desc: a value is compared with every element of an unpacked array in the set, constants and signals, in inside and case inside
// @lrm: VLX-DATAFLOW, 11.4.13, 12.5.4
// @top: top
module top (input logic [7:0] a, input logic [7:0] tab [2], input logic s,
            output logic y, z, w, output logic [1:0] k);
  localparam logic [7:0] OPS [3] = '{8'h10, 8'h2?, 8'h30};
  localparam logic [3:0] M [2][2] = '{'{4'd1, 4'd2}, '{4'd3, 4'd4}};
  assign y = a inside {OPS};
  assign z = a inside {tab, 8'hff};
  assign w = a[3:0] inside {M[s]};
  always_comb
    case (a) inside
      OPS: k = 2'd1;
      tab: k = 2'd2;
      default: k = 2'd0;
    endcase
endmodule
