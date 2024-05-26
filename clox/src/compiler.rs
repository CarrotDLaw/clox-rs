use crate::{scanner::*, token::*, vm::*};

#[derive(Default)]
pub struct Compiler;

impl Compiler {
  pub fn new() -> Compiler {
    Compiler
  }

  pub fn compile(&self, source: &str) -> Result<(), InterpretError> {
    let mut scanner = Scanner::new(source);
    let mut line = 0_usize;

    loop {
      let token = scanner.scan_token()?;
      if token.get_line() != line {
        print!("{:4} ", token.get_line());
        line = token.get_line()
      } else {
        print!("   | ");
      }
      println!("{token}");

      if token.is_type(&TokenType::Eof) {
        break;
      }
    }

    Ok(())
  }
}
