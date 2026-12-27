// @test: codegen
// @desc: rtlil of interfaces inside an interface, passed on whole and one by one, of an interface with an output port and one with an interface port, which is read through both, and of two ports bound to one interface
// @lrm: VLX-RTLIL, 25.3, 25.5
// @top: top
interface cell_if;
  logic [3:0] v;
endinterface

interface group_if (output logic any);
  cell_if c [2] ();
  assign any = |c[0].v | |c[1].v;
endinterface

interface twice_if (cell_if p);
  logic [7:0] v;
  assign v = {p.v, p.v};
endinterface

module drive (cell_if e, input logic [3:0] x);
  assign e.v = x;
endmodule

module fill (group_if g, input logic [3:0] x);
  drive u (.e(g.c[0]), .x(x));
  assign g.c[1].v = ~x;
endmodule

module double (twice_if t, output logic [3:0] y);
  assign y = t.v[7:4] & t.p.v;
endmodule

module copy (cell_if from, cell_if to);
  assign to.v[3:1] = from.v[2:0];
endmodule

module top (input logic [3:0] x, output logic any, output logic [3:0] y, z);
  group_if g (.any);
  cell_if e (), f ();
  twice_if t (.p(g.c[1]));
  fill u (.g, .x);
  assign e.v[0] = x[3], f.v[0] = x[0];
  copy v (.from(g.c[0]), .to(e));
  copy w (.from(f), .to(f));
  assign y = e.v ^ f.v;
  double d (.t, .y(z));
endmodule
