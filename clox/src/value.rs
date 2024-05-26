pub type Value = f64;

#[derive(Default)]
pub struct ValueArray {
  values: Vec<Value>,
}

impl ValueArray {
  pub fn new() -> ValueArray {
    ValueArray { values: Vec::new() }
  }

  pub fn write_value_array(&mut self, value: Value) -> u8 {
    self.values.push(value);
    self.values.len() as u8 - 1
  }

  pub fn free_value_array(&mut self) {
    self.values.clear();
  }

  pub fn print_value(&self, index: u8) {
    print!("{}", self.values[index as usize]);
  }

  pub fn read_value(&self, index: u8) -> Value {
    self.values[index as usize]
  }
}
