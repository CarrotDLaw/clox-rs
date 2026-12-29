use std::num::TryFromIntError;

use crate::value::Value;
use crate::value::ValueArray;

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Chunk {
  code: Vec<u8>,
  lines: Vec<u32>,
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

  pub fn get_count(&self) -> usize {
    self.code.len()
  }

  pub fn get_line(&self, ip: usize) -> u32 {
    self.lines[ip]
  }

  pub fn get_jump_offset(&self, offset: usize) -> u16 {
    u16::from_be_bytes([self.code[offset], self.code[offset + 1]])
  }

  pub fn get_constant(&self, index: usize) -> &Value {
    self.constants.read_value(index)
  }

  pub fn write(&mut self, byte: u8, line: u32) {
    self.code.push(byte);
    self.lines.push(line);
  }

  pub fn write_at(&mut self, offset: usize, byte: u8) {
    self.code[offset] = byte;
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
  pub fn emit_constant(&mut self, val: Value, line: u32) -> &mut Self {
    let idx = self
      .add_constant(val)
      .expect("Too many constants in test chunk");
    self.write(OpCode::Constant.into(), line);
    self.write(idx, line);
    self
  }

  pub fn emit_op(&mut self, op: OpCode, line: u32) -> &mut Self {
    self.write(op.into(), line);
    self
  }
}

#[cfg(any(
  debug_assertions,
  feature = "debug_trace_execution",
  feature = "debug_print_code"
))]
impl Chunk {
  #[cfg(all(
    feature = "debug_print_code",
    not(any(debug_assertions, feature = "debug_trace_execution"))
  ))]
  pub fn disassemble_chunk(&self, name: &str) {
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
      OpCode::Nil => Self::simple_instruction("OP_NIL", offset),
      OpCode::True => Self::simple_instruction("OP_TRUE", offset),
      OpCode::False => Self::simple_instruction("OP_FALSE", offset),
      OpCode::Pop => Self::simple_instruction("OP_POP", offset),
      OpCode::GetLocal => self.byte_instruction("OP_GET_LOCAL", offset),
      OpCode::SetLocal => self.byte_instruction("OP_SET_LOCAL", offset),
      OpCode::GetGlobal => self.constant_instruction("OP_GET_GLOBAL", offset),
      OpCode::DefineGlobal => self.constant_instruction("OP_DEFINE_GLOBAL", offset),
      OpCode::SetGlobal => self.constant_instruction("OP_SET_GLOBAL", offset),
      OpCode::Equal => Self::simple_instruction("OP_EQUAL", offset),
      OpCode::Greater => Self::simple_instruction("OP_GREATER", offset),
      OpCode::Less => Self::simple_instruction("OP_LESS", offset),
      OpCode::Add => Self::simple_instruction("OP_ADD", offset),
      OpCode::Subtract => Self::simple_instruction("OP_SUBTRACT", offset),
      OpCode::Multiply => Self::simple_instruction("OP_MULTIPLY", offset),
      OpCode::Divide => Self::simple_instruction("OP_DIVIDE", offset),
      OpCode::Not => Self::simple_instruction("OP_NOT", offset),
      OpCode::Negate => Self::simple_instruction("OP_NEGATE", offset),
      OpCode::Print => Self::simple_instruction("OP_PRINT", offset),
      OpCode::Jump => self.jump_instruction("OP_JUMP", 1, offset),
      OpCode::JumpIfFalse => self.jump_instruction("OP_JUMP_IF_FALSE", 1, offset),
      OpCode::Loop => self.jump_instruction("OP_LOOP", -1, offset),
      OpCode::Dup => Self::simple_instruction("OP_DUP", offset),
      OpCode::Return => Self::simple_instruction("OP_RETURN", offset),
    }
  }

  fn constant_instruction(&self, name: &str, offset: usize) -> usize {
    let constant = self.code[offset + 1];
    print!("{name:-16} {constant:4} '");
    self.constants.print_value(constant.into());
    println!("'");
    offset + 2
  }

  fn simple_instruction(name: &str, offset: usize) -> usize {
    println!("{name}");
    offset + 1
  }

  fn byte_instruction(&self, name: &str, offset: usize) -> usize {
    let slot = self.code[offset + 1];
    print!("{name:-16} {slot:4}");
    offset + 2
  }

  fn jump_instruction(&self, name: &str, sign: i8, offset: usize) -> usize {
    let jump = usize::from(self.get_jump_offset(offset + 1));
    let jump_to = if sign > 0 {
      offset + 3 + jump
    } else {
      offset + 3 - jump
    };
    print!("{name:-16} {offset:4} -> {jump_to}");
    offset + 3
  }
}

macro_rules! define_opcodes {
  ($($variant:ident),* $(,)?) => {
    #[derive(Clone, Copy, PartialEq)]
    #[repr(u8)]
    pub enum OpCode {
      $($variant),*
    }

    impl From<u8> for OpCode {
      fn from(value: u8) -> Self {
        const VARIANTS: &[OpCode] = &[$(OpCode::$variant),*];
        VARIANTS[usize::from(value)]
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
  Jump,
  JumpIfFalse,
  Loop,
  Dup,
  Return,
}

impl From<OpCode> for u8 {
  fn from(value: OpCode) -> Self {
    value as Self
  }
}
