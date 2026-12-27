/* top */ `ifndef GUARD_NESTED_SVH // guard
`define GUARD_NESTED_SVH
`ifdef NEVER
initial $display("no");
  `else
initial $display("yes");
  `endif
  /* last
line */ `endif /* GUARD_NESTED_SVH */ initial $display("end_of_file"); // end
