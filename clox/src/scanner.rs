use crate::token::Token;
use crate::token::TokenType;

#[derive(Default)]
pub struct Scanner {
  source: Vec<char>,
  start: usize,
  current: usize,
  line: usize,
}

impl Scanner {
  pub fn new(source: &str) -> Self {
    Self {
      source: source.chars().collect(),
      start: 0,
      current: 0,
      line: 1,
    }
  }

  pub fn scan_token(&mut self) -> Token {
    self.skip_whitespace();
    self.start = self.current;

    if self.is_at_end() {
      return self.make_token(TokenType::Eof);
    }

    let c = self.advance();
    match c {
      '(' => self.make_token(TokenType::LeftBracket),
      ')' => self.make_token(TokenType::RightBracket),
      '{' => self.make_token(TokenType::LeftBrace),
      '}' => self.make_token(TokenType::RightBrace),
      ',' => self.make_token(TokenType::Comma),
      '.' => self.make_token(TokenType::Dot),
      '+' => self.make_token(TokenType::Plus),
      '-' => self.make_token(TokenType::Minus),
      '*' => self.make_token(TokenType::Star),
      '/' => self.make_token(TokenType::Slash),
      ';' => self.make_token(TokenType::Semicolon),
      '!' => {
        if self.is_match('=') {
          self.make_token(TokenType::BangEqual)
        } else {
          self.make_token(TokenType::Bang)
        }
      }
      '=' => {
        if self.is_match('=') {
          self.make_token(TokenType::EqualEqual)
        } else {
          self.make_token(TokenType::Equal)
        }
      }
      '<' => {
        if self.is_match('=') {
          self.make_token(TokenType::LessEqual)
        } else {
          self.make_token(TokenType::Less)
        }
      }
      '>' => {
        if self.is_match('=') {
          self.make_token(TokenType::GreaterEqual)
        } else {
          self.make_token(TokenType::Greater)
        }
      }
      '"' => self.string(),
      '0'..='9' => self.number(),
      _ if c.is_valid_for_lox_identifier() => self.identifier(),
      _ => self.make_error_token("Unexpected character."),
    }
  }

  fn identifier(&mut self) -> Token {
    while self.peek().is_valid_for_lox_identifier() {
      self.advance();
    }

    self.make_token(
      self.source[self.start..self.current]
        .iter()
        .collect::<String>()
        .match_lox_keyword(),
    )
  }

  fn number(&mut self) -> Token {
    while self.peek().is_ascii_digit() {
      self.advance();
    }

    if self.peek() == '.' && self.peek_next().is_ascii_digit() {
      self.advance();

      while self.peek().is_ascii_digit() {
        self.advance();
      }
    }

    self.make_token(TokenType::Number)
  }

  fn string(&mut self) -> Token {
    while self.peek() != '"' && !self.is_at_end() {
      if self.peek() == '\n' {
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

  pub fn advance(&mut self) -> char {
    self.current += 1;
    self.source[self.current - 1]
  }

  fn peek(&self) -> char {
    if self.is_at_end() {
      return '\0';
    }

    self.source[self.current]
  }

  fn peek_next(&self) -> char {
    if self.is_at_end() {
      return '\0';
    }

    self.source[self.current + 1]
  }

  fn is_match(&mut self, expected: char) -> bool {
    let res = matches!(self.source.get(self.current), Some(&c) if c == expected);
    if res {
      self.advance();
    }
    res
  }

  fn make_token(&self, token_type: TokenType) -> Token {
    Token::new(
      token_type,
      &self.source[self.start..self.current]
        .iter()
        .collect::<String>(),
      self.line,
    )
  }

  fn make_error_token(&self, message: &str) -> Token {
    Token::new(TokenType::Error, message, self.line)
  }

  fn skip_whitespace(&mut self) {
    loop {
      match self.peek() {
        ' ' | '\r' | '\t' => {
          self.advance();
        }
        '\n' => {
          self.line += 1;
          self.advance();
        }
        '/' if self.peek_next() == '/' => {
          while self.peek() != '\n' && !self.is_at_end() {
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

impl CheckCharacter for char {
  fn is_valid_for_lox_identifier(&self) -> bool {
    self.is_ascii_alphanumeric() || self == &'_'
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
      _ => TokenType::Identifier,
    }
  }
}
