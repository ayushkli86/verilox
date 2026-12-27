// @test: elab
// @desc: types of the bound interface: req 5 bits, state 2 bits, each element of an array of ports 10 bits, also through a modport
// @lrm: 6.18, 25.3, 25.5
// @top: top
interface chan #(parameter int W = 4);
  typedef struct packed { logic valid; logic [W-1:0] data; } req_t;
  typedef enum logic [1:0] {IDLE, BUSY} state_t;
  req_t req;
  state_t state;
  modport sink (input req, state);
endinterface

module user (chan.sink c, output logic busy, output logic [3:0] data);
  typedef c.req_t req_t;
  typedef c.state_t state_t;
  req_t req;
  state_t state;
  assign req = c.req, state = c.state;
  assign busy = req.valid && state == c.BUSY, data = req.data;
endmodule

module pair (chan p [2], output logic [17:0] y);
  for (genvar i = 0; i < 2; i++) begin : g
    typedef p[i].req_t req_t;
    req_t req;
    assign req = p[i].req;
    assign y[i * 9 +: 9] = req.data;
  end
endmodule

module top (output logic busy, output logic [3:0] data, output logic [17:0] y);
  chan c ();
  chan #(.W(9)) w [2] ();
  user u (.c(c), .busy(busy), .data(data));
  pair v (.p(w), .y(y));
endmodule
