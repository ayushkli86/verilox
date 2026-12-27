// @test: elab
// @desc: a case generate compares string literals with a parameter that has no type, is a vector or a string, and types with a type parameter
// @lrm: 27.5, 5.9, 6.23
// @top: top
module buffer #(parameter KIND = "SDR", parameter string MODE = "slow", parameter type T = byte);
  localparam [31:0] WORD = KIND;
  case (KIND)
    "DDR": begin : ddr logic q; end
    "SDR": begin : sdr logic q; end
    default: begin : other logic q; end
  endcase
  case (MODE)
    "fast": begin : fast logic q; end
    "slow": begin : slow logic q; end
    default: begin : none logic q; end
  endcase
  case (WORD)
    "SDR": begin : word_sdr logic q; end
    default: begin : word_other logic q; end
  endcase
  case (type(T))
    type(int): begin : word logic q; end
    type(byte): begin : octet logic q; end
    default: begin : unknown logic q; end
  endcase
endmodule
module top;
  buffer a ();
  buffer #(.KIND("DDR"), .MODE("fast"), .T(int)) b ();
  buffer #("QDR", "off", real) c ();
endmodule
