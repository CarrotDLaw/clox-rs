use std::num::TryFromIntError;

use crate::value::*;

#[derive(Default)]
pub struct Chunk {
  code: Vec<u8>,
  lines: Vec<usize>,
  constants: ValueArray,
}

impl Chunk {
  pub fn new() -> Self {
    Self {
      code: Vec::new(),
      lines: Vec::new(),
      constants: ValueArray::new(),
    }
  }

  pub fn get_line(&self, ip: usize) -> usize {
    self.lines[ip]
  }

  pub fn get_constant(&self, index: usize) -> &Value {
    &self.constants.read_value(index)
  }

  pub fn free_chunk(&mut self) {
    self.code.clear();
    self.lines.clear();
    self.constants.free_value_array();
  }

  pub fn write_chunk(&mut self, byte: u8, line: usize) {
    self.code.push(byte);
    self.lines.push(line);
  }

  pub fn add_constant(&mut self, value: Value) -> Result<u8, TryFromIntError> {
    let count = self.constants.write_value_array(value);
    u8::try_from(count)
  }

  pub fn read_byte(&self, ip: usize) -> u8 {
    self.code[ip]
  }
}

#[cfg(test)]
impl Chunk {
  pub fn emit_constant(&mut self, val: Value, line: usize) -> &mut Self {
    let idx = self
      .add_constant(val)
      .expect("Too many constants in test chunk");
    self.write_chunk(OpCode::Constant.into(), line);
    self.write_chunk(idx, line);
    self
  }

  pub fn emit_op(&mut self, op: OpCode, line: usize) -> &mut Self {
    self.write_chunk(op.into(), line);
    self
  }
}

#[cfg(any(
  debug_assertions,
  feature = "debug_trace_execution",
  feature = "debug_print_code"
))]
impl Chunk {
  pub fn disassemble_chunk(&mut self, name: &str) {
    println!("== {name} ==");

    let mut offset = 0;
    while offset < self.code.len() {
      offset = self.disassemble_instruction(offset);
    }
  }

  pub fn disassemble_instruction(&self, offset: usize) -> usize {
    print!("{offset:04} ");
    if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
      print!("   | ");
    } else {
      print!("{:4} ", self.lines[offset]);
    }

    match self.code[offset].into() {
      OpCode::Constant => self.constant_instruction("OP_CONSTANT", offset),
      OpCode::Nil => self.simple_instruction("OP_NIL", offset),
      OpCode::True => self.simple_instruction("OP_TRUE", offset),
      OpCode::False => self.simple_instruction("OP_FALSE", offset),
      OpCode::Pop => self.simple_instruction("OP_POP", offset),
      OpCode::GetLocal => self.byte_instruction("OP_GET_LOCAL", offset),
      OpCode::SetLocal => self.byte_instruction("OP_SET_LOCAL", offset),
      OpCode::GetGlobal => self.constant_instruction("OP_GET_GLOBAL", offset),
      OpCode::DefineGlobal => self.constant_instruction("OP_DEFINE_GLOBAL", offset),
      OpCode::SetGlobal => self.constant_instruction("OP_SET_GLOBAL", offset),
      OpCode::Equal => self.simple_instruction("OP_EQUAL", offset),
      OpCode::Greater => self.simple_instruction("OP_GREATER", offset),
      OpCode::Less => self.simple_instruction("OP_LESS", offset),
      OpCode::Add => self.simple_instruction("OP_ADD", offset),
      OpCode::Subtract => self.simple_instruction("OP_SUBTRACT", offset),
      OpCode::Multiply => self.simple_instruction("OP_MULTIPLY", offset),
      OpCode::Divide => self.simple_instruction("OP_DIVIDE", offset),
      OpCode::Not => self.simple_instruction("OP_NOT", offset),
      OpCode::Negate => self.simple_instruction("OP_NEGATE", offset),
      OpCode::Print => self.simple_instruction("OP_PRINT", offset),
      OpCode::Return => self.simple_instruction("OP_RETURN", offset),
    }
  }

  fn constant_instruction(&self, name: &str, offset: usize) -> usize {
    let constant = self.code[offset + 1];
    print!("{name:-16} {constant:4} '");
    self.constants.print_value(constant.into());
    println!("'");
    offset + 2
  }

  fn simple_instruction(&self, name: &str, offset: usize) -> usize {
    println!("{name}");
    offset + 1
  }

  fn byte_instruction(&self, name: &str, offset: usize) -> usize {
    let slot = self.code[offset + 1];
    print!("{name:-16} {slot:4} '");
    offset + 2
  }
}

macro_rules! define_opcodes {
  ($($variant:ident),* $(,)?) => {
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum OpCode {
      $($variant),*
    }

    impl From<u8> for OpCode {
      fn from(value: u8) -> Self {
        const VARIANTS: &[OpCode] = &[$(OpCode::$variant),*];
        VARIANTS[value as usize]
      }
    }
  };
}

define_opcodes! {
  Constant,
  Nil,
  True,
  False,
  Pop,
  GetLocal,
  SetLocal,
  GetGlobal,
  DefineGlobal,
  SetGlobal,
  Equal,
  Greater,
  Less,
  Add,
  Subtract,
  Multiply,
  Divide,
  Not,
  Negate,
  Print,
  Return,
}

impl From<OpCode> for u8 {
  fn from(value: OpCode) -> Self {
    value as Self
  }
}
