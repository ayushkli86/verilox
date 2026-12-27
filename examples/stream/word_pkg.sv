// word_pkg.sv
package word_pkg;
  typedef struct packed {
    logic       last;
    logic [7:0] data;
  } word_t;
endpackage
