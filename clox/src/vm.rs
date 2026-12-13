use crate::{chunk::*, compiler::*, value::*};

#[derive(Default)]
pub struct Vm {
  ip: u8,
  stack: Vec<Value>,
  chunk: Chunk,
}

impl Vm {
  pub fn new() -> Self {
    Self {
      ip: 0,
      stack: Vec::new(),
      chunk: Chunk::new(),
    }
  }

  pub fn interpret(&mut self, source: &str) -> Result<(), InterpretError> {
    let mut chunk = Chunk::new();
    let mut compiler = Compiler::new(&mut chunk);
    compiler.compile(source)?;

    self.ip = 0;
    self.chunk = chunk;
    self.run()
  }

  fn run(&mut self) -> Result<(), InterpretError> {
    loop {
      #[cfg(any(debug_assertions, feature = "debug_trace_execution"))]
      {
        print!("          ");
        for slot in &self.stack {
          print!("[ {slot} ]");
        }
        println!();
        self.chunk.disassemble_instruction(self.ip);
      }

      let instruction = self.read_byte();

      match instruction {
        OpCode::Constant => {
          let constant = self.read_constant().clone();
          self.stack.push(constant);
        }
        OpCode::Nil => self.stack.push(Value::Nil),
        OpCode::True => self.stack.push(Value::Boolean(true)),
        OpCode::False => self.stack.push(Value::Boolean(false)),
        OpCode::Equal => {
          let a = self.pop();
          let b = self.pop();
          self.stack.push(Value::Boolean(a == b));
        }
        OpCode::Greater => self.binary_op(|a, b| Value::Boolean(a > b))?,
        OpCode::Less => self.binary_op(|a, b| Value::Boolean(a < b))?,
        OpCode::Add => self.binary_op(|a, b| a + b)?,
        OpCode::Subtract => self.binary_op(|a, b| a - b)?,
        OpCode::Multiply => self.binary_op(|a, b| a * b)?,
        OpCode::Divide => self.binary_op(|a, b| a / b)?,
        OpCode::Not => {
          let v = self.pop();
          self.stack.push(Value::Boolean(v.is_falsy()));
        }
        OpCode::Negate => {
          if !self.peek(0).is_number() {
            return self.runtime_error(&"Operand must be a number.");
          }

          let v = self.pop();
          self.stack.push(-v);
        }
        OpCode::Return => {
          println!("{}", self.pop());
          return Ok(());
        }
      }
    }
  }

  fn pop(&mut self) -> Value {
    self.stack.pop().unwrap()
  }

  fn peek(&self, distance: usize) -> &Value {
    &self.stack[self.stack.len() - distance - 1]
  }

  fn reset_stack(&mut self) {
    self.stack.clear();
  }

  fn binary_op(
    &mut self,
    operation: fn(a: Value, b: Value) -> Value,
  ) -> Result<(), InterpretError> {
    if !(self.peek(0).is_number() && self.peek(1).is_number())
      && !(self.peek(0).is_string() && self.peek(1).is_string())
    {
      return self.runtime_error(&"Operands must be two numbers or two strings");
    }

    let b = self.pop();
    let a = self.pop();
    self.stack.push(operation(a, b));
    Ok(())
  }

  fn read_byte(&mut self) -> OpCode {
    let byte = self.chunk.read_byte(self.ip);
    self.ip += 1;
    byte
  }

  fn read_constant(&mut self) -> &Value {
    let index = self.chunk.read_byte(self.ip) as u8;
    self.ip += 1;
    self.chunk.get_constant(index)
  }

  fn runtime_error<T: ToString>(&mut self, err_msg: &T) -> Result<(), InterpretError> {
    let line = self.chunk.get_line(self.ip - 1);
    eprintln!("{}", err_msg.to_string());
    eprintln!("[line {line}] in script");
    self.reset_stack();
    Err(InterpretError::RuntimeError)
  }
}

pub enum InterpretError {
  CompileError,
  RuntimeError,
}

impl InterpretError {
  pub fn is_compile_error(&self) -> bool {
    if let &Self::CompileError = self {
      return true;
    }

    false
  }

  pub fn is_runtime_error(&self) -> bool {
    if let &Self::RuntimeError = self {
      return true;
    }

    false
  }
}
