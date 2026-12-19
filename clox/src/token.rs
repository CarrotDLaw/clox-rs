use std::fmt;

#[derive(Debug, Default, Clone)]
pub struct Token {
  token_type: TokenType,
  lexeme: String,
  line: usize,
}

impl Token {
  pub fn new(token_type: TokenType, lexeme: &str, line: usize) -> Self {
    Self {
      token_type,
      lexeme: lexeme.to_string(),
      line,
    }
  }

  pub fn new_eof(line: usize) -> Self {
    Self {
      token_type: TokenType::Eof,
      lexeme: String::new(),
      line,
    }
  }

  pub fn get_type(&self) -> TokenType {
    self.token_type
  }

  pub fn get_lexeme(&self) -> &str {
    &self.lexeme
  }

  pub fn get_line(&self) -> usize {
    self.line
  }

  pub fn has_type(&self, token_type: TokenType) -> bool {
    self.token_type == token_type
  }

  pub fn has_any_type(&self, token_types: &[TokenType]) -> bool {
    token_types.contains(&self.token_type)
  }
}

impl fmt::Display for Token {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(f, "{:?} {}", self.token_type, self.lexeme)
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
