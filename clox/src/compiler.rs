use std::collections::HashMap;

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

type ParseFn = fn(&mut Compiler, bool);

#[derive(Copy, Clone)]
struct ParseRule {
  prefix: Option<ParseFn>,
  infix: Option<ParseFn>,
  precedence: Precedence,
}

impl ParseRule {
  const fn new(prefix: Option<ParseFn>, infix: Option<ParseFn>, precedence: Precedence) -> Self {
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
  rules: [ParseRule; TokenType::Eof.idx() + 1],
  string_constants: HashMap<String, u8>,
  locals: Vec<Local>,
  scope_depth: usize,
}

impl<'a> Compiler<'a> {
  pub fn new(chunk: &'a mut Chunk) -> Self {
    let mut rules = [ParseRule::new(None, None, Precedence::None); (TokenType::Eof.idx() + 1)];

    rules[TokenType::LeftBracket.idx()] =
      ParseRule::new(Some(|c, b| c.grouping(b)), None, Precedence::None);
    rules[TokenType::RightBracket.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::LeftBrace.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::RightBrace.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Comma.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Dot.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Minus.idx()] = ParseRule::new(
      Some(|c, b| c.unary(b)),
      Some(|c, b| c.binary(b)),
      Precedence::Term,
    );
    rules[TokenType::Plus.idx()] = ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Term);
    rules[TokenType::Semicolon.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Slash.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Factor);
    rules[TokenType::Star.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Factor);
    rules[TokenType::Bang.idx()] = ParseRule::new(Some(|c, b| c.unary(b)), None, Precedence::None);
    rules[TokenType::BangEqual.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Equality);
    rules[TokenType::Equal.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::EqualEqual.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Equality);
    rules[TokenType::Greater.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Comparison);
    rules[TokenType::GreaterEqual.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Comparison);
    rules[TokenType::Less.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Comparison);
    rules[TokenType::LessEqual.idx()] =
      ParseRule::new(None, Some(|c, b| c.binary(b)), Precedence::Comparison);
    rules[TokenType::Identifier.idx()] =
      ParseRule::new(Some(|c, b| c.variable(b)), None, Precedence::None);
    rules[TokenType::String.idx()] =
      ParseRule::new(Some(|c, b| c.string(b)), None, Precedence::None);
    rules[TokenType::Number.idx()] =
      ParseRule::new(Some(|c, b| c.number(b)), None, Precedence::None);
    rules[TokenType::And.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Class.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Else.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::False.idx()] =
      ParseRule::new(Some(|c, b| c.literal(b)), None, Precedence::None);
    rules[TokenType::For.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Fun.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::If.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Nil.idx()] = ParseRule::new(Some(|c, b| c.literal(b)), None, Precedence::None);
    rules[TokenType::Or.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Print.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Return.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Super.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::This.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::True.idx()] =
      ParseRule::new(Some(|c, b| c.literal(b)), None, Precedence::None);
    rules[TokenType::Var.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::While.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Break.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Error.idx()] = ParseRule::new(None, None, Precedence::None);
    rules[TokenType::Eof.idx()] = ParseRule::new(None, None, Precedence::None);

    Self {
      scanner: Scanner::default(),
      parser: Parser::default(),
      chunk,
      rules,
      string_constants: HashMap::new(),
      locals: Vec::new(),
      scope_depth: 0,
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

      if !self.parser.current.has_type(TokenType::Error) {
        break;
      }

      let message = self.parser.current.get_lexeme().to_string();
      self.error_at_current(&message);
    }
  }

  fn consume(&mut self, token_type: TokenType, message: &str) {
    if self.parser.current.has_type(token_type) {
      self.advance();
      return;
    }

    self.error_at_current(message);
  }

  fn is_match(&mut self, token_type: TokenType) -> bool {
    if !self.parser.current.has_type(token_type) {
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
    constant.unwrap_or_else(|_| {
      self.error("Too many constants in one chunk.");
      0
    })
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

  fn begin_scope(&mut self) {
    self.scope_depth += 1;
  }

  fn end_scope(&mut self) {
    self.scope_depth -= 1;

    while (self.locals.len() > 0)
      && self
        .locals
        .last()
        .is_some_and(|l| l.depth.is_some_and(|d| d > self.scope_depth))
    {
      self.emit_byte(OpCode::Pop.into());
      self.locals.pop();
    }
  }

  fn binary(&mut self, _can_assign: bool) {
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
      _ => unreachable!(),
    }
  }

  fn literal(&mut self, _can_assign: bool) {
    match self.parser.previous.get_type() {
      TokenType::False => self.emit_byte(OpCode::False.into()),
      TokenType::True => self.emit_byte(OpCode::True.into()),
      TokenType::Nil => self.emit_byte(OpCode::Nil.into()),
      _ => unreachable!(),
    }
  }

  fn grouping(&mut self, _can_assign: bool) {
    self.expression();
    self.consume(TokenType::RightBracket, "Expect ')' after expression.");
  }

  fn number(&mut self, _can_assign: bool) {
    let value = self.parser.previous.get_lexeme().parse::<f64>().unwrap();
    self.emit_constant(Value::Number(value));
  }

  fn string(&mut self, _can_assign: bool) {
    let len = self.parser.previous.get_lexeme().len();
    self.emit_constant(Value::String(
      self.parser.previous.get_lexeme()[1..(len - 1)].into(),
    ));
  }

  fn named_variable(&mut self, name: &str, can_assign: bool) {
    let (arg, get_op, set_op) = if let Some(arg) = self.resolve_local(name) {
      (arg, OpCode::GetLocal, OpCode::SetLocal)
    } else {
      (
        self.identifier_constant(name),
        OpCode::GetGlobal,
        OpCode::SetGlobal,
      )
    };

    if can_assign && self.is_match(TokenType::Equal) {
      self.expression();
      self.emit_bytes(set_op.into(), arg);
    } else {
      self.emit_bytes(get_op.into(), arg);
    }
  }

  fn variable(&mut self, can_assign: bool) {
    self.named_variable(&self.parser.previous.get_lexeme().to_string(), can_assign);
  }

  fn unary(&mut self, _can_assign: bool) {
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

    let can_assign = precedence <= Precedence::Assignment;
    let prefix_rule = prefix_rule.unwrap();
    prefix_rule(self, can_assign);

    while precedence <= self.get_rule(self.parser.current.get_type()).precedence {
      self.advance();
      let infix_rule = self
        .get_rule(self.parser.previous.get_type())
        .infix
        .unwrap();
      infix_rule(self, can_assign);
    }

    if can_assign && self.is_match(TokenType::Equal) {
      self.error("Invalid assignment target.");
    }
  }

  fn identifier_constant(&mut self, name: &str) -> u8 {
    if let Some(&v) = self.string_constants.get(name) {
      return v;
    }

    let index = self.make_constant(Value::String(name.into()));
    self.string_constants.insert(name.to_string(), index);
    index
  }

  fn resolve_local(&mut self, name: &str) -> Option<u8> {
    for (i, l) in self.locals.iter().enumerate().rev() {
      if l.name == name {
        if l.depth.is_none() {
          self.error("Can't read local variable in its own initializer.");
        }

        return Some(i as u8);
      }
    }

    None
  }

  fn add_local(&mut self, name: &str) {
    if u8::try_from(self.scope_depth).is_err() {
      self.error("Too many local variables in function.");
      return;
    }

    self.locals.push(Local::new(name, None));
  }

  fn declare_variable(&mut self) {
    if self.scope_depth == 0 {
      return;
    }

    let name = self.parser.previous.get_lexeme().to_string();
    if self
      .locals
      .iter()
      .rev()
      .take_while(|l| l.depth.is_none_or(|d| d >= self.scope_depth))
      .any(|l| l.name == name)
    {
      self.error("Already a variable with this name in this scope.");
    }

    self.add_local(&name);
  }

  fn parse_variable(&mut self, error_message: &str) -> u8 {
    self.consume(TokenType::Identifier, error_message);

    self.declare_variable();
    if self.scope_depth > 0 {
      return 0;
    }

    let lexeme_str = self.parser.previous.get_lexeme().to_string();
    self.identifier_constant(&lexeme_str)
  }

  fn mark_initialised(&mut self) {
    self.locals.last_mut().unwrap().depth = Some(self.scope_depth);
  }

  fn define_variable(&mut self, global: u8) {
    if self.scope_depth > 0 {
      self.mark_initialised();
      return;
    }

    self.emit_bytes(OpCode::DefineGlobal.into(), global);
  }

  fn get_rule(&self, token_type: TokenType) -> ParseRule {
    self.rules[token_type.idx()]
  }

  fn expression(&mut self) {
    self.parse_precedence(Precedence::Assignment);
  }

  fn block(&mut self) {
    while !self.parser.current.has_type(TokenType::RightBrace)
      && !self.parser.current.has_type(TokenType::Eof)
    {
      self.declaration();
    }

    self.consume(TokenType::RightBrace, "Expect '}' after block.");
  }

  fn var_declaration(&mut self) {
    let global = self.parse_variable("Expect variable name.");

    if self.is_match(TokenType::Equal) {
      self.expression();
    } else {
      self.emit_byte(OpCode::Nil.into());
    }

    self.consume(
      TokenType::Semicolon,
      "Expect ';' after variable declaration.",
    );

    self.define_variable(global);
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

    while !self.parser.current.has_type(TokenType::Eof) {
      if self.parser.previous.has_type(TokenType::Semicolon) {
        return;
      }

      if self.parser.current.has_any_type(&[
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
    if self.is_match(TokenType::Var) {
      self.var_declaration();
    } else {
      self.statement();
    }

    if self.parser.panic_mode {
      self.synchronise();
    }
  }

  fn statement(&mut self) {
    if self.is_match(TokenType::Print) {
      self.print_statement();
    } else if self.is_match(TokenType::LeftBrace) {
      self.begin_scope();
      self.block();
      self.end_scope();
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

    if token.has_type(TokenType::Eof) {
      eprint!(" at end");
    } else if token.has_type(TokenType::Error) {
      // nothing
    } else {
      eprint!(" at '{}'", token.get_lexeme());
    }

    eprintln!(": {message}");
    self.parser.had_error = true;
  }
}

struct Local {
  name: String,
  depth: Option<usize>,
}

impl Local {
  fn new(name: &str, depth: Option<usize>) -> Self {
    Self {
      name: name.to_string(),
      depth,
    }
  }
}
