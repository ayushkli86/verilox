// @test: codegen
// @desc: elaborated output writes each x and z bit of a constant, large reals and the blanks in strings, and one module for each pattern
// @lrm: VLX-EMIT, 5.7.1, 5.7.2, 5.9, 23.10
// @top: top
module match #(parameter logic [7:0] PATTERN = 0) (input logic [7:0] code, output logic hit);
  assign hit = code ==? PATTERN;
endmodule

module top (input logic [31:0] code, output logic load, first, second, output logic [39:0] wide);
  localparam logic [31:0] LOAD = 32'b0000000??????????000?????0000011;
  localparam logic [39:0] DIGIT = 8'hx3;
  localparam logic [7:0] ALL = 'x;
  localparam logic [3:0] LEADING = 4'b0x01;
  localparam int LOWEST = 32'h8000_0000;
  localparam real RATE = 5.0e9;
  localparam string TEXT = "a  b ; { c }";
  assign load = code ==? LOAD;
  assign wide = DIGIT;
  match #(.PATTERN(8'b0000_1?0?)) u_first (.code(code[7:0]), .hit(first));
  match #(.PATTERN(8'b0000_0?1?)) u_second (.code(code[7:0]), .hit(second));
endmodule
