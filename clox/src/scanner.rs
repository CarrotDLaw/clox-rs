use crate::token::Token;
use crate::token::TokenType;

pub struct Scanner<'src> {
  source: &'src str,
  start: usize,
  current: usize,
  line: u32,
}

impl<'src> Scanner<'src> {
  pub fn new(source: &'src str) -> Self {
    Self {
      source,
      start: 0,
      current: 0,
      line: 1,
    }
  }

  pub fn scan_token(&mut self) -> Token<'src> {
    self.skip_whitespace();
    self.start = self.current;

    if self.is_at_end() {
      return self.make_token(TokenType::Eof);
    }

    let c = self.advance();
    match c {
      b'(' => self.make_token(TokenType::LeftBracket),
      b')' => self.make_token(TokenType::RightBracket),
      b'{' => self.make_token(TokenType::LeftBrace),
      b'}' => self.make_token(TokenType::RightBrace),
      b',' => self.make_token(TokenType::Comma),
      b'.' => self.make_token(TokenType::Dot),
      b'+' => self.make_token(TokenType::Plus),
      b'-' => self.make_token(TokenType::Minus),
      b'*' => self.make_token(TokenType::Star),
      b'/' => self.make_token(TokenType::Slash),
      b':' => self.make_token(TokenType::Colon),
      b';' => self.make_token(TokenType::Semicolon),
      b'!' => {
        if self.is_match(b'=') {
          self.make_token(TokenType::BangEqual)
        } else {
          self.make_token(TokenType::Bang)
        }
      }
      b'=' => {
        if self.is_match(b'=') {
          self.make_token(TokenType::EqualEqual)
        } else {
          self.make_token(TokenType::Equal)
        }
      }
      b'<' => {
        if self.is_match(b'=') {
          self.make_token(TokenType::LessEqual)
        } else {
          self.make_token(TokenType::Less)
        }
      }
      b'>' => {
        if self.is_match(b'=') {
          self.make_token(TokenType::GreaterEqual)
        } else {
          self.make_token(TokenType::Greater)
        }
      }
      b'"' => self.string(),
      b'0'..=b'9' => self.number(),
      _ if c.is_valid_for_lox_identifier() => self.identifier(),
      _ => self.make_error_token("Unexpected character."),
    }
  }

  fn identifier(&mut self) -> Token<'src> {
    while self.peek().is_valid_for_lox_identifier() {
      self.advance();
    }

    self.make_token(self.source[self.start..self.current].match_lox_keyword())
  }

  fn number(&mut self) -> Token<'src> {
    while self.peek().is_ascii_digit() {
      self.advance();
    }

    if self.peek() == b'.' && self.peek_next().is_ascii_digit() {
      self.advance();

      while self.peek().is_ascii_digit() {
        self.advance();
      }
    }

    self.make_token(TokenType::Number)
  }

  fn string(&mut self) -> Token<'src> {
    while self.peek() != b'"' && !self.is_at_end() {
      if self.peek() == b'\n' {
        self.line += 1;
      }
      self.advance();
    }

    if self.is_at_end() {
      return self.make_error_token("Unterminated string.");
    }

    self.advance();
    self.make_token(TokenType::String)
  }

  fn is_at_end(&self) -> bool {
    self.current == self.source.len()
  }

  fn advance(&mut self) -> u8 {
    self.current += 1;
    self.source.as_bytes()[self.current - 1]
  }

  fn peek(&self) -> u8 {
    self
      .source
      .as_bytes()
      .get(self.current)
      .copied()
      .unwrap_or(b'\0')
  }

  fn peek_next(&self) -> u8 {
    self
      .source
      .as_bytes()
      .get(self.current + 1)
      .copied()
      .unwrap_or(b'\0')
  }

  fn is_match(&mut self, expected: u8) -> bool {
    let res = self.source.as_bytes().get(self.current) == Some(&expected);
    if res {
      self.advance();
    }
    res
  }

  fn make_token(&self, token_type: TokenType) -> Token<'src> {
    Token::new(
      token_type,
      &self.source[self.start..self.current],
      self.line,
    )
  }

  fn make_error_token(&self, message: &'src str) -> Token<'src> {
    Token::new(TokenType::Error, message, self.line)
  }

  fn skip_whitespace(&mut self) {
    loop {
      match self.peek() {
        b' ' | b'\r' | b'\t' => {
          self.advance();
        }
        b'\n' => {
          self.line += 1;
          self.advance();
        }
        b'/' if self.peek_next() == b'/' => {
          while self.peek() != b'\n' && !self.is_at_end() {
            self.advance();
          }
        }
        _ => return,
      }
    }
  }
}

trait CheckCharacter {
  fn is_valid_for_lox_identifier(&self) -> bool;
}

impl CheckCharacter for u8 {
  fn is_valid_for_lox_identifier(&self) -> bool {
    self.is_ascii_alphanumeric() || *self == b'_'
  }
}

trait MatchIdentifier {
  fn match_lox_keyword(&self) -> TokenType;
}

impl MatchIdentifier for str {
  fn match_lox_keyword(&self) -> TokenType {
    match self {
      "and" => TokenType::And,
      "class" => TokenType::Class,
      "else" => TokenType::Else,
      "false" => TokenType::False,
      "for" => TokenType::For,
      "fun" => TokenType::Fun,
      "if" => TokenType::If,
      "nil" => TokenType::Nil,
      "or" => TokenType::Or,
      "print" => TokenType::Print,
      "return" => TokenType::Return,
      "super" => TokenType::Super,
      "this" => TokenType::This,
      "true" => TokenType::True,
      "var" => TokenType::Var,
      "while" => TokenType::While,
      "break" => TokenType::Break,
      "continue" => TokenType::Continue,
      "switch" => TokenType::Switch,
      "case" => TokenType::Case,
      "default" => TokenType::Default,
      _ => TokenType::Identifier,
    }
  }
}
