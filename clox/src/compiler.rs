use crate::{chunk::*, scanner::*, token::*, value::*, vm::*};

struct Parser {
  current: Token,
  previous: Token,
  had_error: bool,
  panic_mode: bool,
}

impl Parser {
  fn default() -> Self {
    Self {
      current: Token::default(),
      previous: Token::default(),
      had_error: false,
      panic_mode: false,
    }
  }
}

#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Precedence {
  None,
  Assignment, // =
  Or,         // or
  And,        // and
  Equality,   // == !=
  Comparison, // < > <= >=
  Term,       // + -
  Factor,     // * /
  Unary,      // ! -
  Call,       // . ()
  Primary,
}

impl From<usize> for Precedence {
  fn from(value: usize) -> Self {
    match value {
      0 => Precedence::None,
      1 => Precedence::Assignment,
      2 => Precedence::Or,
      3 => Precedence::And,
      4 => Precedence::Equality,
      5 => Precedence::Comparison,
      6 => Precedence::Term,
      7 => Precedence::Factor,
      8 => Precedence::Unary,
      9 => Precedence::Call,
      10 => Precedence::Primary,
      _ => Precedence::None,
    }
  }
}

impl Precedence {
  fn next(self) -> Self {
    (self as usize + 1).into()
  }

  // fn previous(self) -> Self {
  //   (self as usize - 1).into()
  // }
}

#[derive(Copy, Clone)]
struct ParseRule {
  prefix: Option<fn(&mut Compiler)>,
  infix: Option<fn(&mut Compiler)>,
  precedence: Precedence,
}

impl ParseRule {
  fn new(
    prefix: Option<fn(&mut Compiler)>,
    infix: Option<fn(&mut Compiler)>,
    precedence: Precedence,
  ) -> Self {
    Self {
      prefix,
      infix,
      precedence,
    }
  }
}

pub struct Compiler<'a> {
  scanner: Scanner,
  parser: Parser,
  chunk: &'a mut Chunk,
  rules: [ParseRule; TokenType::Eof as usize + 1],
}

impl<'a> Compiler<'a> {
  pub fn new(chunk: &'a mut Chunk) -> Self {
    let mut rules = [ParseRule::new(None, None, Precedence::None); TokenType::Eof as usize + 1];
    rules[TokenType::LeftBracket as usize] =
      ParseRule::new(Some(|c| c.grouping()), None, Precedence::None);
    rules[TokenType::RightBracket as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::LeftBrace as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::RightBrace as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Comma as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Dot as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Minus as usize] =
      ParseRule::new(Some(|c| c.unary()), Some(|c| c.binary()), Precedence::Term);
    rules[TokenType::Plus as usize] = ParseRule::new(None, Some(|c| c.binary()), Precedence::Term);
    rules[TokenType::Semicolon as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Slash as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Factor);
    rules[TokenType::Star as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Factor);
    rules[TokenType::Bang as usize] = ParseRule::new(Some(|c| c.unary()), None, Precedence::None);
    rules[TokenType::BangEqual as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Equality);
    rules[TokenType::Equal as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::EqualEqual as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Equality);
    rules[TokenType::Greater as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Comparison);
    rules[TokenType::GreaterEqual as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Comparison);
    rules[TokenType::Less as usize] =
      ParseRule::new(None, Some(|c| c.binary()), Precedence::Comparison);
    rules[TokenType::LessEqual as usize] = ParseRule::new(None, None, Precedence::Comparison);
    rules[TokenType::Identifier as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::String as usize] =
      ParseRule::new(Some(|c| c.string()), None, Precedence::None);
    rules[TokenType::Number as usize] =
      ParseRule::new(Some(|c| c.number()), None, Precedence::None);
    rules[TokenType::And as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Class as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Else as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::False as usize] =
      ParseRule::new(Some(|c| c.literal()), None, Precedence::None);
    rules[TokenType::For as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Fun as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::If as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Nil as usize] = ParseRule::new(Some(|c| c.literal()), None, Precedence::None);
    rules[TokenType::Or as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Print as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Return as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Super as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::This as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::True as usize] = ParseRule::new(Some(|c| c.literal()), None, Precedence::None);
    rules[TokenType::Var as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::While as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Break as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Error as usize] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Eof as usize] = ParseRule::new(None, None, Precedence::None);

    Self {
      scanner: Scanner::default(),
      parser: Parser::default(),
      chunk,
      rules,
    }
  }

  pub fn compile(&mut self, source: &str) -> Result<(), InterpretError> {
    self.scanner = Scanner::new(source);
    self.advance();

    while !self.is_match(TokenType::Eof) {
      self.declaration();
    }

    self.consume(TokenType::Eof, "Expect end of expression.");
    self.end_compiler();

    if self.parser.had_error {
      Err(InterpretError::CompileError)
    } else {
      Ok(())
    }
  }

  fn advance(&mut self) {
    self.parser.previous = self.parser.current.clone();

    loop {
      self.parser.current = self.scanner.scan_token();

      if !self.parser.current.is_type(TokenType::Error) {
        break;
      }

      let message = self.parser.current.get_lexeme().to_string();
      self.error_at_current(&message);
    }
  }

  fn consume(&mut self, token_type: TokenType, message: &str) {
    if self.parser.current.is_type(token_type) {
      self.advance();
      return;
    }

    self.error_at_current(message);
  }

  fn is_match(&mut self, token_type: TokenType) -> bool {
    if !self.parser.current.is_type(token_type) {
      return false;
    }

    self.advance();
    true
  }

  fn emit_byte(&mut self, byte: u8) {
    self
      .chunk
      .write_chunk(byte, self.parser.previous.get_line());
  }

  fn emit_bytes(&mut self, byte1: u8, byte2: u8) {
    self.emit_byte(byte1);
    self.emit_byte(byte2);
  }

  fn emit_return(&mut self) {
    self.emit_byte(OpCode::Return.into());
  }

  fn make_constant(&mut self, value: Value) -> u8 {
    let constant = self.chunk.add_constant(value);
    if constant.is_err() {
      self.error("Too many constants in one chunk.");
      return 0;
    }

    constant.unwrap()
  }

  fn emit_constant(&mut self, value: Value) {
    let constant = self.make_constant(value);
    self.emit_bytes(OpCode::Constant.into(), constant);
  }

  fn end_compiler(&mut self) {
    self.emit_return();

    #[cfg(all(
      feature = "debug_print_code",
      not(any(debug_assertions, feature = "debug_trace_execution"))
    ))]
    {
      if !self.parser.had_error {
        self.chunk.disassemble_chunk("code");
      }
    }
  }

  fn binary(&mut self) {
    let operator_type = self.parser.previous.get_type();
    let rule = self.get_rule(operator_type);
    self.parse_precedence(rule.precedence.next());

    match operator_type {
      TokenType::BangEqual => self.emit_bytes(OpCode::Equal.into(), OpCode::Not.into()),
      TokenType::EqualEqual => self.emit_byte(OpCode::Equal.into()),
      TokenType::Greater => self.emit_byte(OpCode::Greater.into()),
      TokenType::GreaterEqual => self.emit_bytes(OpCode::Less.into(), OpCode::Not.into()),
      TokenType::Less => self.emit_byte(OpCode::Less.into()),
      TokenType::LessEqual => self.emit_bytes(OpCode::Greater.into(), OpCode::Not.into()),
      TokenType::Plus => self.emit_byte(OpCode::Add.into()),
      TokenType::Minus => self.emit_byte(OpCode::Subtract.into()),
      TokenType::Star => self.emit_byte(OpCode::Multiply.into()),
      TokenType::Slash => self.emit_byte(OpCode::Divide.into()),
      _ => (), // unreachable
    }
  }

  fn literal(&mut self) {
    match self.parser.previous.get_type() {
      TokenType::False => self.emit_byte(OpCode::False.into()),
      TokenType::True => self.emit_byte(OpCode::True.into()),
      TokenType::Nil => self.emit_byte(OpCode::Nil.into()),
      _ => unreachable!(),
    }
  }

  fn grouping(&mut self) {
    self.expression();
    self.consume(TokenType::RightBracket, "Expect ')' after expression.");
  }

  fn number(&mut self) {
    let value = self.parser.previous.get_lexeme().parse::<f64>().unwrap();
    self.emit_constant(Value::Number(value));
  }

  fn string(&mut self) {
    let len = self.parser.previous.get_lexeme().len();
    self.emit_constant(Value::String(
      self.parser.previous.get_lexeme()[1..(len - 1)].into(),
    ));
  }

  fn unary(&mut self) {
    let operator_type = self.parser.previous.get_type();

    // compile the operand
    self.parse_precedence(Precedence::Unary);

    match operator_type {
      TokenType::Minus => self.emit_byte(OpCode::Negate.into()),
      TokenType::Bang => self.emit_byte(OpCode::Not.into()),
      _ => unreachable!(),
    }
  }

  fn parse_precedence(&mut self, precedence: Precedence) {
    self.advance();
    let prefix_rule = self.get_rule(self.parser.previous.get_type()).prefix;
    if prefix_rule.is_none() {
      self.error("Expect expression.");
      return;
    }

    let prefix_rule = prefix_rule.unwrap();
    prefix_rule(self);

    while precedence <= self.get_rule(self.parser.current.get_type()).precedence {
      self.advance();
      let infix_rule = self
        .get_rule(self.parser.previous.get_type())
        .infix
        .unwrap();
      infix_rule(self);
    }
  }

  fn get_rule(&self, token_type: TokenType) -> ParseRule {
    self.rules[token_type as usize]
  }

  fn expression(&mut self) {
    self.parse_precedence(Precedence::Assignment);
  }

  fn expression_statement(&mut self) {
    self.expression();
    self.consume(TokenType::Semicolon, "Expect ';' after expression.");
    self.emit_byte(OpCode::Pop.into());
  }

  fn print_statement(&mut self) {
    self.expression();
    self.consume(TokenType::Semicolon, "Expect ';' after value.");
    self.emit_byte(OpCode::Print.into());
  }

  fn synchronise(&mut self) {
    self.parser.panic_mode = false;

    while !self.parser.current.is_type(TokenType::Eof) {
      if self.parser.previous.is_type(TokenType::Semicolon) {
        return;
      }

      if self.parser.current.is_types(&[
        TokenType::Class,
        TokenType::Fun,
        TokenType::Var,
        TokenType::For,
        TokenType::If,
        TokenType::While,
        TokenType::Print,
        TokenType::Return,
      ]) {
        return;
      }

      self.advance();
    }
  }

  fn declaration(&mut self) {
    self.statement();

    if self.parser.panic_mode {
      self.synchronise();
    }
  }

  fn statement(&mut self) {
    if self.is_match(TokenType::Print) {
      self.print_statement();
    } else {
      self.expression_statement();
    }
  }

  fn error_at_current(&mut self, message: &str) {
    let current = self.parser.current.clone();
    self.error_at(&current, message);
  }

  fn error(&mut self, message: &str) {
    let previous = self.parser.previous.clone();
    self.error_at(&previous, message);
  }

  fn error_at(&mut self, token: &Token, message: &str) {
    if self.parser.panic_mode {
      return;
    }

    self.parser.panic_mode = true;
    eprint!("[line {}] Error", token.get_line());

    if token.is_type(TokenType::Eof) {
      eprint!(" at end");
    } else if token.is_type(TokenType::Error) {
      // nothing
    } else {
      eprint!(" at '{}'", token.get_lexeme());
    }

    eprintln!(": {message}");
    self.parser.had_error = true;
  }
}
