// names.sv
interface bus_if;
  logic [7:0] data;
endinterface

module source (bus_if bus, input logic [7:0] d);
  assign bus.data = d;
endmodule

module inverter (input logic a, output logic y);
  assign y = ~a;
endmodule

module top (
  input  logic       clk,
  input  logic [4:0] a,
  input  logic [7:0] d,
  output logic [6:0] y
);
  typedef struct packed {logic [1:0] hi; logic lo;} pair_t;
  pair_t      r;
  logic [3:0] tab [2];
  logic       \sum.0 ;

  for (genvar i = 0; i < 2; i++) begin : g
    inverter u (.a(a[i]), .y(y[i]));
  end
  if (1) begin
    inverter v (.a(a[2]), .y(y[2]));
  end
  inverter w [1:0] (.a(a[4:3]), .y(y[4:3]));

  bus_if b ();
  source s (.bus(b), .d);

  always_ff @(posedge clk) begin
    r      <= a[2:0];
    tab[0] <= a[3:0];
    tab[1] <= tab[0];
  end
  assign \sum.0 = a[0] ^ r.lo;
  assign y[5]   = \sum.0 ;
  assign y[6]   = ^b.data;
endmodule
