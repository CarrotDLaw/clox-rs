use std::{fmt, ops, rc::Rc};

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Value {
  Boolean(bool),
  Number(f64),
  String(Rc<str>),
  Nil,
  Return,
}

impl Value {
  pub fn is_number(&self) -> bool {
    matches!(self, Self::Number(_))
  }

  pub fn is_string(&self) -> bool {
    matches!(self, Self::String(_))
  }

  pub fn is_falsy(&self) -> bool {
    matches!(self, Self::Nil | Self::Boolean(false))
  }
}

impl fmt::Display for Value {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Value::Boolean(b) => write!(f, "{b}"),
      Value::Number(n) => write!(f, "{n}"),
      Value::String(s) => write!(f, "{s}"),
      Value::Nil => write!(f, "nil"),
      _ => Ok(()),
    }
  }
}

impl ops::Add for Value {
  type Output = Self;

  fn add(self, rhs: Self) -> Self::Output {
    match (self, rhs) {
      (Self::Number(a), Self::Number(b)) => Self::Number(a + b),
      (Self::String(a), Self::String(b)) => Self::String(format!("{a}{b}").into()),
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

#[derive(Default)]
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

  pub fn free_value_array(&mut self) {
    self.values.clear();
  }

  pub fn print_value(&self, index: u8) {
    print!("{}", self.values[index as usize]);
  }

  pub fn read_value(&self, index: u8) -> &Value {
    &self.values[index as usize]
  }
}
