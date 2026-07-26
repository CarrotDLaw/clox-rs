use crate::{chunk::*, compiler::*, value::*};

#[derive(Default)]
pub struct Vm {
  ip: u8,
  stack: Vec<Value>,
}

impl Vm {
  pub fn new() -> Vm {
    Vm {
      ip: 0,
      stack: Vec::new(),
    }
  }

  pub fn interpret(&mut self, source: &str) -> Result<(), InterpretError> {
    let mut chunk = Chunk::new();
    let mut compiler = Compiler::new(&mut chunk);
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
        }
        OpCode::Add => self.binary_op(|a, b| a + b),
        OpCode::Subtract => self.binary_op(|a, b| a - b),
        OpCode::Multiply => self.binary_op(|a, b| a * b),
        OpCode::Divide => self.binary_op(|a, b| a / b),
        OpCode::Negate => {
          if let Some(top) = self.stack.last_mut() {
            *top = -*top;
          }
        }
        OpCode::Return => {
          self.stack.pop();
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
  CompileError,
  RuntimeError,
}

impl InterpretError {
  pub fn is_compile_error(&self) -> bool {
    if let &InterpretError::CompileError = self {
      return true;
    }

    false
  }

  pub fn is_runtime_error(&self) -> bool {
    if let &InterpretError::RuntimeError = self {
      return true;
    }

    false
  }
}
