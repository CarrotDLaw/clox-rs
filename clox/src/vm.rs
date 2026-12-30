use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::chunk::OpCode;
use crate::compiler::Compiler;
use crate::function::Function;
use crate::value::Value;

struct CallFrame {
  function: Rc<Function>,
  ip: usize,
  // the first slot that a function can use
  slot_offset: usize,
}

impl CallFrame {
  fn new(function: Rc<Function>, ip: usize, slot_offset: usize) -> Self {
    Self {
      function,
      ip,
      slot_offset,
    }
  }
}

#[derive(Default)]
pub struct Vm {
  frames: Vec<CallFrame>,
  stack: Vec<Value>,
  globals: HashMap<Rc<String>, Value>,
}

impl Vm {
  const FRAMES_MAX: usize = 64;
  const STACK_MAX: usize = Self::FRAMES_MAX * (u8::MAX as usize + 1);

  pub fn new() -> Self {
    Self {
      frames: Vec::with_capacity(Self::FRAMES_MAX),
      stack: Vec::with_capacity(Self::STACK_MAX),
      globals: HashMap::with_capacity(Self::FRAMES_MAX),
    }
  }

  pub fn interpret(&mut self, source: &str) -> Result<Value, InterpretError> {
    let function = Rc::new(Compiler::new(source).compile()?);

    self.stack.push(Value::Function(Rc::clone(&function)));
    self.frames.push(CallFrame::new(function, 0, 0));

    self.run()
  }

  #[expect(clippy::too_many_lines)]
  fn run(&mut self) -> Result<Value, InterpretError> {
    loop {
      #[cfg(any(debug_assertions, feature = "debug_trace_execution"))]
      {
        print!("          ");
        for slot in &self.stack {
          print!("[ {slot} ]");
        }
        println!();
        self
          .frame()
          .function
          .chunk()
          .disassemble_instruction(self.frame().ip);
      }

      let instruction = self.read_byte().into();

      match instruction {
        OpCode::Constant => {
          let constant = self.read_constant().clone();
          self.stack.push(constant);
        }
        OpCode::Nil => self.stack.push(Value::Nil),
        OpCode::True => self.stack.push(Value::Boolean(true)),
        OpCode::False => self.stack.push(Value::Boolean(false)),
        OpCode::Pop => {
          self.pop();
        }
        OpCode::GetLocal => {
          let slot = self.read_byte();
          self
            .stack
            .push(self.stack[self.frame().slot_offset + usize::from(slot)].clone());
        }
        OpCode::SetLocal => {
          let slot = self.read_byte();
          let slot_offset = self.frame().slot_offset;
          self.stack[slot_offset + usize::from(slot)] = self.peek(0).clone();
        }
        OpCode::GetGlobal => {
          let index = self.read_byte();
          let Value::String(name) = self.frame().function.chunk().get_constant(index.into()) else {
            unreachable!();
          };
          if let Some(v) = self.globals.get(name.as_ref()) {
            self.stack.push(v.clone());
          } else {
            let name = Rc::clone(name);
            return Err(self.runtime_error(format!("Undefined variable '{name}'.")));
          }
        }
        OpCode::DefineGlobal => {
          let index = self.read_byte();
          let Value::String(name) = self.frame().function.chunk().get_constant(index.into()) else {
            unreachable!();
          };
          let name = Rc::clone(name);
          let value = self.stack.pop().unwrap_or(Value::Return);
          self.globals.insert(name, value);
        }
        OpCode::SetGlobal => {
          let index = self.read_byte();
          let Value::String(name) = self.frame().function.chunk().get_constant(index.into()) else {
            unreachable!();
          };
          let name = Rc::clone(name);
          if let Some(v) = self.globals.get_mut(name.as_ref()) {
            v.clone_from(&self.stack[self.stack.len() - 1]);
          } else {
            return Err(self.runtime_error(format!("Undefined variable '{name}'.")));
          }
        }
        OpCode::Equal => {
          let a = self.pop();
          let b = self.pop();
          self.stack.push(Value::Boolean(a == b));
        }
        OpCode::Greater => self.binary_op(|a, b| Value::Boolean(a > b))?,
        OpCode::Less => self.binary_op(|a, b| Value::Boolean(a < b))?,
        OpCode::Add => match (self.peek(0), self.peek(1)) {
          (Value::Number(_), Value::Number(_)) | (Value::String(_), Value::String(_)) => {
            let b = self.pop();
            let a = self.pop();
            self.stack.push(a + b);
          }
          _ => {
            return Err(self.runtime_error("Operands must be two numbers or two strings."));
          }
        },
        OpCode::Subtract => self.binary_op(|a, b| Value::Number(a - b))?,
        OpCode::Multiply => self.binary_op(|a, b| Value::Number(a * b))?,
        OpCode::Divide => self.binary_op(|a, b| Value::Number(a / b))?,
        OpCode::Not => {
          let v = self.pop();
          self.stack.push(Value::Boolean(v.is_falsy()));
        }
        OpCode::Negate => {
          if !self.peek(0).is_number() {
            return Err(self.runtime_error("Operand must be a number."));
          }
          let v = self.pop();
          self.stack.push(-v);
        }
        OpCode::Print => {
          let v = self.pop();
          println!("{v}");
        }
        OpCode::Jump => {
          let offset = self.read_short();
          self.frame_mut().ip += usize::from(offset);
        }
        OpCode::JumpIfFalse => {
          let offset = self.read_short();
          if self.peek(0).is_falsy() {
            self.frame_mut().ip += usize::from(offset);
          }
        }
        OpCode::Loop => {
          let offset = self.read_short();
          self.frame_mut().ip -= usize::from(offset);
        }
        OpCode::Dup => {
          let v = self.peek(0).clone();
          self.stack.push(v);
        }
        OpCode::Return => {
          let v = self.pop();
          return Ok(v);
        }
      }
    }
  }

  fn pop(&mut self) -> Value {
    self.stack.pop().unwrap_or(Value::Return)
  }

  fn peek(&self, distance: usize) -> &Value {
    &self.stack[self.stack.len() - distance - 1]
  }

  fn reset_stack(&mut self) {
    self.stack.clear();
    self.frames.clear();
  }

  fn binary_op<F: FnOnce(f64, f64) -> Value>(
    &mut self,
    operation: F,
  ) -> Result<(), InterpretError> {
    let (Value::Number(b), Value::Number(a)) = (self.peek(0), self.peek(1)) else {
      return Err(self.runtime_error("Operands must be numbers."));
    };

    let res = operation(*a, *b);
    self.pop();
    self.pop();
    self.stack.push(res);
    Ok(())
  }

  fn read_byte(&mut self) -> u8 {
    self.frame_mut().ip += 1;
    self.frame().function.chunk().read_byte(self.frame().ip - 1)
  }

  fn read_short(&mut self) -> u16 {
    self.frame_mut().ip += 2;
    self
      .frame()
      .function
      .chunk()
      .get_jump_offset(self.frame().ip - 2)
  }

  fn read_constant(&mut self) -> &Value {
    let index = self.frame().function.chunk().read_byte(self.frame().ip);
    self.frame_mut().ip += 1;
    self.frame().function.chunk().get_constant(index.into())
  }

  fn runtime_error<T: fmt::Display>(&mut self, err_msg: T) -> InterpretError {
    let line = self.frame().function.chunk().get_line(self.frame().ip - 1);
    eprintln!("{err_msg}");
    eprintln!("[line {line}] in script");
    self.reset_stack();

    InterpretError::RuntimeError
  }
  #[expect(clippy::unwrap_used)]
  fn frame(&self) -> &CallFrame {
    self.frames.last().unwrap()
  }

  #[expect(clippy::unwrap_used)]
  fn frame_mut(&mut self) -> &mut CallFrame {
    self.frames.last_mut().unwrap()
  }
}

#[derive(Debug, PartialEq)]
pub enum InterpretError {
  CompileError,
  RuntimeError,
}

impl InterpretError {
  pub fn is_compile_error(&self) -> bool {
    matches!(self, Self::CompileError)
  }

  pub fn is_runtime_error(&self) -> bool {
    matches!(self, Self::RuntimeError)
  }
}

#[cfg(test)]
mod test {
  use super::*;
  use crate::chunk::Chunk;

  impl Vm {
    fn run_test_chunk(&mut self, chunk: Chunk) -> Result<Value, InterpretError> {
      let mut function = Function::new();
      *function.chunk_mut() = chunk;
      let function = Rc::new(function);

      self.stack.push(Value::Function(Rc::clone(&function)));
      self.frames.push(CallFrame::new(function, 0, 0));
      self.run()
    }
  }

  #[test]
  fn test_vm_negate_and_add() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(10.0), 1)
      .emit_op(OpCode::Negate, 1)
      .emit_constant(Value::Number(4.0), 1)
      .emit_op(OpCode::Add, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Number(-6.0)));
  }

  #[test]
  fn test_vm_add() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(1.5), 1)
      .emit_constant(Value::Number(2.5), 1)
      .emit_op(OpCode::Add, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Number(4.0)));
  }

  #[test]
  fn test_vm_multiply() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(3.0), 1)
      .emit_constant(Value::Number(4.0), 1)
      .emit_op(OpCode::Multiply, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Number(12.0)));
  }

  #[test]
  fn test_vm_subtract() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(10.0), 1)
      .emit_constant(Value::Number(3.0), 1)
      .emit_op(OpCode::Subtract, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Number(7.0)));
  }

  #[test]
  fn test_vm_divide() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(15.0), 1)
      .emit_constant(Value::Number(3.0), 1)
      .emit_op(OpCode::Divide, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Number(5.0)));
  }

  #[test]
  fn test_vm_not_bool() {
    // `!true`
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(false)));
  }

  #[test]
  fn test_vm_not_nil() {
    // `!nil`
    // nil is falsy in lox
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::Nil, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_bool_equal_true() {
    // `true == true`
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_bool_equal_false() {
    // `true == false`
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::False, 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(false)));
  }

  #[test]
  fn test_vm_bool_not_equal() {
    // `true != false`
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::False, 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_cross_type_equal() {
    // `1.0 == true`
    // different types in lox are never equal
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(1.0), 1)
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(false)));
  }

  #[test]
  fn test_vm_comparisons() {
    // `!(5 - 4 > 3 * 2 == !nil)`
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(5.0), 1)
      .emit_constant(Value::Number(4.0), 1)
      .emit_op(OpCode::Subtract, 1)
      .emit_constant(Value::Number(3.0), 1)
      .emit_constant(Value::Number(2.0), 1)
      .emit_op(OpCode::Multiply, 1)
      .emit_op(OpCode::Greater, 1)
      .emit_op(OpCode::Nil, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_number_greater() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(5.0), 1)
      .emit_constant(Value::Number(3.0), 1)
      .emit_op(OpCode::Greater, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_number_less() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(3.0), 1)
      .emit_constant(Value::Number(5.0), 1)
      .emit_op(OpCode::Less, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_number_greater_equal() {
    // `5 >= 5` compiles to `!(5 < 5)` -> `Less` followed by `Not`
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(5.0), 1)
      .emit_constant(Value::Number(5.0), 1)
      .emit_op(OpCode::Less, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_number_less_equal() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(5.0), 1)
      .emit_constant(Value::Number(3.0), 1)
      .emit_op(OpCode::Greater, 1)
      .emit_op(OpCode::Not, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(false)));
  }

  #[test]
  fn test_vm_number_equal() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(42.0), 1)
      .emit_constant(Value::Number(42.0), 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(true)));
  }

  #[test]
  fn test_vm_number_not_equal() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(42.0), 1)
      .emit_constant(Value::Number(40.0), 1)
      .emit_op(OpCode::Equal, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::Boolean(false)));
  }

  #[test]
  fn test_vm_string_concatenation() {
    // `"hello, " + "world!"
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::string("hello, "), 1)
      .emit_constant(Value::string("world!"), 1)
      .emit_op(OpCode::Add, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Ok(Value::string("hello, world!")));
  }

  #[test]
  fn test_vm_err_negate_bool() {
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::Negate, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_negate_nil() {
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::Nil, 1)
      .emit_op(OpCode::Negate, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_negate_string() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::string("hello"), 1)
      .emit_op(OpCode::Negate, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_add_number_and_string() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(1.0), 1)
      .emit_constant(Value::string("a"), 1)
      .emit_op(OpCode::Add, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_add_bools() {
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::False, 1)
      .emit_op(OpCode::Add, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_subtract_strings() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::string("a"), 1)
      .emit_constant(Value::string("b"), 1)
      .emit_op(OpCode::Subtract, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_multiply_bool_and_number() {
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_constant(Value::Number(2.0), 1)
      .emit_op(OpCode::Multiply, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_divide_nil() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(10.0), 1)
      .emit_op(OpCode::Nil, 1)
      .emit_op(OpCode::Divide, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_greater_bools() {
    let mut chunk = Chunk::new();
    chunk
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::False, 1)
      .emit_op(OpCode::Greater, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_err_less_strings() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::string("a"), 1)
      .emit_constant(Value::string("b"), 1)
      .emit_op(OpCode::Less, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
  }

  #[test]
  fn test_vm_stack_cleared_on_runtime_error() {
    let mut chunk = Chunk::new();
    chunk
      .emit_constant(Value::Number(99.0), 1)
      .emit_op(OpCode::True, 1)
      .emit_op(OpCode::Negate, 1)
      .emit_op(OpCode::Return, 1);

    let mut vm = Vm::new();
    assert_eq!(vm.run_test_chunk(chunk), Err(InterpretError::RuntimeError));
    assert_eq!(vm.stack, [] as [Value; 0]);
  }
}
