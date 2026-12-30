use std::fmt;
use std::ops;
use std::rc::Rc;

use crate::function::Function;

#[derive(Clone, Debug)]
pub enum Value {
  Boolean(bool),
  Number(f64),
  String(Rc<String>),
  Function(Rc<Function>),
  Nil,
  Return,
}

impl Value {
  pub fn string(s: &str) -> Self {
    Self::String(Rc::new(s.to_string()))
  }

  pub fn is_function(&self) -> bool {
    matches!(self, Self::Function(_))
  }

  pub fn is_number(&self) -> bool {
    matches!(self, Self::Number(_))
  }

  pub fn is_falsy(&self) -> bool {
    matches!(self, Self::Nil | Self::Boolean(false))
  }
}

impl PartialEq for Value {
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Boolean(a), Self::Boolean(b)) => a == b,
      (Self::Number(a), Self::Number(b)) => a == b,
      (Self::String(a), Self::String(b)) => a == b,
      (Self::Function(a), Self::Function(b)) => Rc::ptr_eq(a, b),
      (Self::Nil, Self::Nil) | (Self::Return, Self::Return) => true,
      _ => false,
    }
  }
}

impl fmt::Display for Value {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Value::Boolean(b) => write!(f, "{b}"),
      Value::Number(n) => write!(f, "{n}"),
      Value::String(s) => write!(f, "{s}"),
      Value::Function(func) => write!(f, "{func}"),
      Value::Nil => write!(f, "nil"),
      Value::Return => Ok(()),
    }
  }
}

impl ops::Add for Value {
  type Output = Self;

  fn add(self, rhs: Self) -> Self::Output {
    match (self, rhs) {
      (Self::Number(a), Self::Number(b)) => Self::Number(a + b),
      (Self::String(mut a), Self::String(b)) => {
        if let Some(s) = Rc::get_mut(&mut a) {
          s.push_str(&b);
          Self::String(a)
        } else {
          let mut s = String::with_capacity(a.len() + b.len());
          s.push_str(&a);
          s.push_str(&b);
          Self::String(Rc::new(s))
        }
      }
      _ => unreachable!(),
    }
  }
}

impl ops::Sub for Value {
  type Output = Self;

  fn sub(self, rhs: Self) -> Self::Output {
    match (self, rhs) {
      (Self::Number(a), Self::Number(b)) => Self::Number(a - b),
      _ => unreachable!(),
    }
  }
}

impl ops::Mul for Value {
  type Output = Self;

  fn mul(self, rhs: Self) -> Self::Output {
    match (self, rhs) {
      (Self::Number(a), Self::Number(b)) => Self::Number(a * b),
      _ => unreachable!(),
    }
  }
}

impl ops::Div for Value {
  type Output = Self;

  fn div(self, rhs: Self) -> Self::Output {
    match (self, rhs) {
      (Self::Number(a), Self::Number(b)) => Self::Number(a / b),
      _ => unreachable!(),
    }
  }
}

impl ops::Neg for Value {
  type Output = Self;

  fn neg(self) -> Self::Output {
    match self {
      Self::Number(n) => Self::Number(-n),
      _ => unreachable!(),
    }
  }
}

#[derive(Clone, Debug, Default)]
pub struct ValueArray {
  values: Vec<Value>,
}

impl ValueArray {
  pub fn new() -> Self {
    Self { values: Vec::new() }
  }

  pub fn write_value_array(&mut self, value: Value) -> usize {
    let count = self.values.len();
    self.values.push(value);
    count
  }

  #[cfg(any(
    debug_assertions,
    feature = "debug_trace_execution",
    feature = "debug_print_code"
  ))]
  pub fn print_value(&self, index: usize) {
    print!("{}", self.values[index]);
  }

  pub fn read_value(&self, index: usize) -> &Value {
    &self.values[index]
  }
}
