use crate::value::*;

#[derive(Default)]
pub struct Chunk {
  code: Vec<u8>,
  lines: Vec<usize>,
  constants: ValueArray,
}

impl Chunk {
  pub fn new() -> Chunk {
    Chunk {
      code: Vec::new(),
      lines: Vec::new(),
      constants: ValueArray::new(),
    }
  }

  pub fn free_chunk(&mut self) {
    self.code.clear();
    self.lines.clear();
    self.constants.free_value_array();
  }

  pub fn write_chunk(&mut self, byte: OpCode, line: usize) {
    self.code.push(byte.into());
    self.lines.push(line);
  }

  pub fn add_constant(&mut self, value: Value) -> usize {
    self.constants.write_value_array(value)
  }

  pub fn disassemble_chunk(&mut self, name: &str) {
    println!("== {name} ==");

    let mut offset = 0;
    while offset < self.code.len() {
      offset = self.disassemble_instruction(offset);
    }
  }

  pub fn disassemble_instruction(&mut self, offset: usize) -> usize {
    print!("{offset:04} ");

    if offset > 0 && self.lines.get(offset) == self.lines.get(offset - 1) {
      print!("   | ");
    } else {
      print!("{:4} ", self.lines.get(offset).unwrap_or(&0));
    }

    let instruction = self.code.get(offset);
    if let Some(&instruction) = instruction {
      match instruction.into() {
        OpCode::OpConstant => return self.constant_instruction("OP_CONSTANT", offset),
        OpCode::OpReturn => return self.simple_instruction("OP_RETURN", offset),
        OpCode::Unknown => return offset + 1,
      }
    }

    offset + 1
  }

  pub fn constant_instruction(&mut self, name: &str, offset: usize) -> usize {
    let constant = self.code.get(offset + 1).unwrap_or(&0);
    print!("{name:-16} {constant:4} '");
    self.constants.print_value(*constant as usize);
    println!("'");
    offset + 2
  }

  pub fn simple_instruction(&mut self, name: &str, offset: usize) -> usize {
    println!("{name}");
    offset + 1
  }
}

pub enum OpCode {
  OpConstant,
  OpReturn,
  Unknown,
}

impl From<u8> for OpCode {
  fn from(value: u8) -> OpCode {
    match value {
      0 => OpCode::OpConstant,
      1 => OpCode::OpReturn,
      _ => OpCode::Unknown,
    }
  }
}

impl From<OpCode> for u8 {
  fn from(value: OpCode) -> u8 {
    value as u8
  }
}

impl From<usize> for OpCode {
  fn from(value: usize) -> OpCode {
    match value {
      0 => OpCode::OpConstant,
      1 => OpCode::OpReturn,
      _ => OpCode::Unknown,
    }
  }
}

impl From<OpCode> for usize {
  fn from(value: OpCode) -> usize {
    value as usize
  }
}
