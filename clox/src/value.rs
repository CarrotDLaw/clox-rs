pub type Value = f64;

#[derive(Default)]
pub struct ValueArray {
  values: Vec<Value>,
}

impl ValueArray {
  pub fn new() -> ValueArray {
    ValueArray { values: Vec::new() }
  }

  pub fn write_value_array(&mut self, value: Value) -> usize {
    self.values.push(value);
    self.values.len() - 1
  }

  pub fn free_value_array(&mut self) {
    self.values.clear();
  }

  pub fn print_value(&self, index: usize) {
    print!("{}", self.values.get(index).unwrap_or(&0.0));
  }
}
