use std::fmt;

use crate::chunk::Chunk;

const SCRIPT_FUNCTION_NAME: &str = "<script>";

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Function {
  arity: usize,
  chunk: Chunk,
  name: String,
}

impl Function {
  pub fn new() -> Self {
    Self {
      arity: 0,
      chunk: Chunk::new(),
      name: String::new(),
    }
  }

  pub fn chunk(&self) -> &Chunk {
    &self.chunk
  }

  pub fn chunk_mut(&mut self) -> &mut Chunk {
    &mut self.chunk
  }

  pub fn name(&self) -> &str {
    if self.is_script() {
      return SCRIPT_FUNCTION_NAME;
    }

    &self.name
  }

  pub fn is_function(&self) -> bool {
    !self.name.is_empty()
  }

  pub fn is_script(&self) -> bool {
    self.name.is_empty()
  }
}

impl fmt::Display for Function {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if self.name.is_empty() {
      return write!(f, "{SCRIPT_FUNCTION_NAME}");
    }

    write!(f, "<fn {}>", self.name)
  }
}
