use std::process::exit;

use clox::chunk::*;

fn main() {
  let mut chunk = Chunk::new();

  let constant = chunk.add_constant(1.2);
  chunk.write_chunk(OpCode::OpConstant, 123);
  chunk.write_chunk(constant.into(), 123);

  chunk.write_chunk(OpCode::OpReturn, 123);
  chunk.disassemble_chunk("test chunk");

  exit(0);
}
