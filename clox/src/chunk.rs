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

  pub fn get_line(&self, ip: u8) -> usize {
    self.lines[ip as usize]
  }

  pub fn get_constant(&self, index: u8) -> Value {
    self.constants.read_value(index)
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

  pub fn disassemble_chunk(&mut self, name: &str) {
    println!("== {name} ==");

    let mut offset = 0_u8;
    while offset < self.code.len() as u8 {
      offset = self.disassemble_instruction(offset);
    }
  }

  pub fn disassemble_instruction(&self, offset: u8) -> u8 {
    print!("{offset:04} ");
    if offset > 0 && self.lines[offset as usize] == self.lines[offset as usize - 1] {
      print!("   | ");
    } else {
      print!("{:4} ", self.lines[offset as usize]);
    }

    match self.code[offset as usize].into() {
      OpCode::Constant => self.constant_instruction("OP_CONSTANT", offset),
      OpCode::Add => self.simple_instruction("OP_ADD", offset),
      OpCode::Subtract => self.simple_instruction("OP_SUBTRACT", offset),
      OpCode::Multiply => self.simple_instruction("OP_MULTIPLY", offset),
      OpCode::Divide => self.simple_instruction("OP_DIVIDE", offset),
      OpCode::Negate => self.simple_instruction("OP_NEGATE", offset),
      OpCode::Return => self.simple_instruction("OP_RETURN", offset),
      OpCode::Unknown => {
        eprintln!("Unknown opcode {}", self.code[offset as usize]);
        offset + 1
      }
    }
  }

  pub fn constant_instruction(&self, name: &str, offset: u8) -> u8 {
    let constant = self.code[offset as usize + 1];
    print!("{name:-16} {constant:4} '");
    self.constants.print_value(constant);
    println!("'");
    offset + 2
  }

  pub fn simple_instruction(&self, name: &str, offset: u8) -> u8 {
    println!("{name}");
    offset + 1
  }

  pub fn read_byte(&self, ip: u8) -> OpCode {
    self.code[ip as usize].into()
  }
}

pub enum OpCode {
  Constant,
  Add,
  Subtract,
  Multiply,
  Divide,
  Negate,
  Return,
  Unknown = 255,
}

impl From<u8> for OpCode {
  fn from(value: u8) -> OpCode {
    match value {
      0 => OpCode::Constant,
      1 => OpCode::Add,
      2 => OpCode::Subtract,
      3 => OpCode::Multiply,
      4 => OpCode::Divide,
      5 => OpCode::Negate,
      6 => OpCode::Return,
      _ => OpCode::Unknown,
    }
  }
}

impl From<OpCode> for u8 {
  fn from(value: OpCode) -> u8 {
    value as u8
  }
}
