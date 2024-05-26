use crate::{chunk::*, compiler::*, value::*};

const STACK_MAX: u16 = 256;

#[derive(Default)]
pub struct VM {
  ip: u8,
  stack: Vec<Value>,
}

impl VM {
  pub fn new() -> VM {
    VM {
      ip: 0,
      stack: Vec::new(),
    }
  }

  pub fn interpret(&mut self, source: &str) -> Result<(), InterpretError> {
    let mut chunk = Chunk::new();
    let mut compiler = Compiler::new();
    compiler.compile(source)?;

    self.ip = 0;
    
    self.run(&chunk)
  }

  fn run(&mut self, chunk: &Chunk) -> Result<(), InterpretError> {
    loop {
      #[cfg(feature = "debug_trace_execution")]
      {
        print!("          ");
        for slot in &self.stack {
          print!("[ {slot} ]");
        }
        println!();
        chunk.disassemble_instruction(self.ip);
      }

      let instruction = self.read_byte(chunk);

      match instruction {
        OpCode::Constant => {
          let constant = self.read_constant(chunk);
          self.stack.push(constant);
          println!("{constant}");
        }
        OpCode::Add => self.binary_op(|a, b| a + b),
        OpCode::Subtract => self.binary_op(|a, b| a - b),
        OpCode::Multiply => self.binary_op(|a, b| a * b),
        OpCode::Divide => self.binary_op(|a, b| a / b),
        OpCode::Negate => {
          let value = -self.stack.pop().unwrap();
          self.stack.push(value);
        }
        OpCode::Return => {
          println!("{}", self.stack.pop().unwrap());
          return Ok(());
        }
        OpCode::Unknown => todo!(),
      }
    }
  }

  fn binary_op(&mut self, operation: fn(a: Value, b: Value) -> Value) {
    let b = self.stack.pop().unwrap();
    let a = self.stack.pop().unwrap();
    self.stack.push(operation(a, b));
  }

  fn read_byte(&mut self, chunk: &Chunk) -> OpCode {
    let byte = chunk.read_byte(self.ip);
    self.ip += 1;
    byte
  }

  fn read_constant(&mut self, chunk: &Chunk) -> Value {
    let index = chunk.read_byte(self.ip) as u8;
    self.ip += 1;
    chunk.get_constant(index)
  }
}

pub enum InterpretError {
  CompileError(String),
  RuntimeError,
}

impl InterpretError {
  pub fn is_compile_error(&self) -> bool {
    if let InterpretError::CompileError(_) = self {
      return true;
    }

    false
  }

  pub fn is_runtime_error(&self) -> bool {
    if let InterpretError::RuntimeError = self {
      return true;
    }

    false
  }
}
