// @test: parse
// @desc: typedef of a type of the interface behind a port or an element of an array of ports, next to a packed array of a named type
// @lrm: 6.18, 25.3
interface bus_if;
  typedef logic [3:0] req_t;
endinterface

module user (bus_if b, bus_if p [2]);
  typedef b.req_t req_t;
  typedef p[0].req_t pair_t [2];
  typedef req_t [3:0] four_t;
  typedef req_t next_t;
endmodule

module top;
  bus_if b ();
  bus_if p [2] ();
  user u (.b(b), .p(p));
endmodule
