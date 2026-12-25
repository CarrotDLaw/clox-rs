use std::fmt;

#[derive(Debug, Default, Clone, Copy)]
pub struct Token<'src> {
  tk_type: TokenType,
  lexeme: &'src str,
  line: usize,
}

impl<'src> Token<'src> {
  pub const fn new(tk_type: TokenType, lexeme: &'src str, line: usize) -> Self {
    Self {
      tk_type,
      lexeme,
      line,
    }
  }

  pub fn get_type(&self) -> TokenType {
    self.tk_type
  }

  pub fn get_lexeme(&self) -> &'src str {
    self.lexeme
  }

  pub fn get_line(&self) -> usize {
    self.line
  }

  pub fn has_type(&self, token_type: TokenType) -> bool {
    self.tk_type == token_type
  }

  pub fn has_any_type(&self, token_types: &[TokenType]) -> bool {
    token_types.contains(&self.tk_type)
  }
}

impl fmt::Display for Token<'_> {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "{:?} {}", self.tk_type, self.lexeme)
  }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum TokenType {
  LeftBracket,
  RightBracket,
  LeftBrace,
  RightBrace,
  Comma,
  Dot,
  Minus,
  Plus,
  Semicolon,
  Slash,
  Star,
  Bang,
  BangEqual,
  Equal,
  EqualEqual,
  Greater,
  GreaterEqual,
  Less,
  LessEqual,
  Identifier,
  String,
  Number,
  And,
  Class,
  Else,
  False,
  For,
  Fun,
  If,
  Nil,
  Or,
  Print,
  Return,
  Super,
  This,
  True,
  Var,
  While,
  Break,
  Continue,
  Error,
  #[default]
  Eof,
}

impl TokenType {
  pub const fn idx(self) -> usize {
    self as usize
  }
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_token_is_type() {
    let token = Token::new(TokenType::Number, "123", 1);
    assert!(token.has_type(TokenType::Number));
    assert!(!token.has_type(TokenType::Nil));
  }
}
