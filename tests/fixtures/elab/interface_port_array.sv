// @test: elab
// @desc: arrays of interface ports take an array, a row of one or a slice, by position: the scopes six are in u, v and r, sz is 6, and each leaf gets one element
// @lrm: 25.3, 25.5, 23.3.3.5
// @top: top
interface chan #(parameter int W = 32);
  logic [W-1:0] d;
  modport sink (input d);
endinterface

module leaf (chan.sink p, output logic [7:0] y);
  assign y = p.d;
endmodule

module bank #(parameter int N = 1) (chan p [N], output logic [7:0] y [N]);
  localparam int SZ = $bits(p[0].d);
  for (genvar i = 0; i < N; i++) begin : g
    if (p[i].W == 6) begin : six
      leaf u (.p(p[i]), .y(y[i]));
    end
  end
endmodule

module top (output logic [7:0] a [2], b [2], c [2], d [2]);
  chan #(.W(6)) x [2] ();
  chan #(.W(6)) z [2][4:1] ();
  bank #(.N(2)) u (.p(x), .y(a));
  bank #(.N(2)) v (.p(z[1][3:2]), .y(b));
  bank #(.N(2)) r (.p(z[0][4:3]), .y(c));
  leaf l [2] (.p(x.sink), .y(d));
endmodule
