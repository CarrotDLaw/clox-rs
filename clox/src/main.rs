use std::process::exit;

use clox::{chunk::*, vm::*};

fn main() {
  let mut vm = VM::new();
  vm.init_vm();

  let mut chunk = Chunk::new();

  let constant = chunk.add_constant(1.2);
  chunk.write_chunk(OpCode::Constant, 123);
  chunk.write_chunk(constant.into(), 123);

  let constant = chunk.add_constant(3.4);
  chunk.write_chunk(OpCode::Constant, 123);
  chunk.write_chunk(constant.into(), 123);

  chunk.write_chunk(OpCode::Add, 123);

  let constant = chunk.add_constant(5.6);
  chunk.write_chunk(OpCode::Constant, 123);
  chunk.write_chunk(constant.into(), 123);

  chunk.write_chunk(OpCode::Divide, 123);
  chunk.write_chunk(OpCode::Negate, 123);

  chunk.write_chunk(OpCode::Return, 123);
  
  chunk.disassemble_chunk("test chunk");
  vm.interpret(&chunk);

  vm.free_vm();
  chunk.free_chunk();

  exit(0);
}
