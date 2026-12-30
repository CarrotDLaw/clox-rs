use std::collections::HashMap;

use crate::chunk::OpCode;
use crate::function::Function;
use crate::scanner::Scanner;
use crate::token::Token;
use crate::token::TokenType;
use crate::value::Value;
use crate::vm::InterpretError;

struct Parser<'src> {
  current: Token<'src>,
  previous: Token<'src>,
  had_error: bool,
  panic_mode: bool,
}

impl Parser<'_> {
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
      1 => Self::Assignment,
      2 => Self::Or,
      3 => Self::And,
      4 => Self::Equality,
      5 => Self::Comparison,
      6 => Self::Term,
      7 => Self::Factor,
      8 => Self::Unary,
      9 => Self::Call,
      10 => Self::Primary,
      _ => Self::None,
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

type ParseFn<'src> = fn(&mut Compiler<'src>, bool);

#[derive(Copy, Clone)]
struct ParseRule<'src> {
  prefix: Option<ParseFn<'src>>,
  infix: Option<ParseFn<'src>>,
  precedence: Precedence,
}

impl<'src> ParseRule<'src> {
  const fn new(
    prefix: Option<ParseFn<'src>>,
    infix: Option<ParseFn<'src>>,
    precedence: Precedence,
  ) -> Self {
    Self {
      prefix,
      infix,
      precedence,
    }
  }
}

pub struct Compiler<'src> {
  scanner: Scanner<'src>,
  parser: Parser<'src>,
  function: Function,
  string_constants: HashMap<&'src str, u8>,
  locals: Vec<Local<'src>>,
  scope_depth: usize,
  innermost_loop_start: Option<usize>,
  innermost_loop_scope_depth: usize,
  break_jumps: Vec<usize>,
}

impl<'src> Compiler<'src> {
  const RULES: [ParseRule<'src>; TokenType::Eof.idx() + 1] = {
    type Prec = Precedence;
    type TkType = TokenType;

    let mut rules = [ParseRule::new(None, None, Prec::None); (TokenType::Eof.idx() + 1)];

    rules[TkType::LeftBracket.idx()] = ParseRule::new(Some(Self::grouping), None, Prec::None);
    rules[TkType::RightBracket.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::LeftBrace.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::RightBrace.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Comma.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Dot.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Minus.idx()] = ParseRule::new(Some(Self::unary), Some(Self::binary), Prec::Term);
    rules[TkType::Plus.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Term);
    rules[TkType::Semicolon.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Slash.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Factor);
    rules[TkType::Star.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Factor);
    rules[TkType::Bang.idx()] = ParseRule::new(Some(Self::unary), None, Prec::None);
    rules[TkType::BangEqual.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Equality);
    rules[TkType::Equal.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::EqualEqual.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Equality);
    rules[TkType::Greater.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Comparison);
    rules[TkType::GreaterEqual.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Comparison);
    rules[TkType::Less.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Comparison);
    rules[TkType::LessEqual.idx()] = ParseRule::new(None, Some(Self::binary), Prec::Comparison);
    rules[TkType::Identifier.idx()] = ParseRule::new(Some(Self::variable), None, Prec::None);
    rules[TkType::String.idx()] = ParseRule::new(Some(Self::string), None, Prec::None);
    rules[TkType::Number.idx()] = ParseRule::new(Some(Self::number), None, Prec::None);
    rules[TkType::And.idx()] = ParseRule::new(None, Some(Self::and), Prec::And);
    rules[TkType::Class.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Else.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::False.idx()] = ParseRule::new(Some(Self::literal), None, Prec::None);
    rules[TkType::For.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Fun.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::If.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Nil.idx()] = ParseRule::new(Some(Self::literal), None, Prec::None);
    rules[TkType::Or.idx()] = ParseRule::new(None, Some(Self::or), Prec::Or);
    rules[TkType::Print.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Return.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Super.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::This.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::True.idx()] = ParseRule::new(Some(Self::literal), None, Prec::None);
    rules[TkType::Var.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::While.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Break.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Continue.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Error.idx()] = ParseRule::new(None, None, Prec::None);
    rules[TkType::Eof.idx()] = ParseRule::new(None, None, Prec::None);

    rules
  };

  pub fn new(source: &'src str) -> Self {
    let locals = {
      let mut v = Vec::with_capacity(usize::from(u8::MAX) + 1);
      v.push(Local::new("", Some(0)));
      v
    };

    Self {
      scanner: Scanner::new(source),
      parser: Parser::default(),
      function: Function::new(),
      string_constants: HashMap::new(),
      locals,
      scope_depth: 0,
      innermost_loop_start: None,
      innermost_loop_scope_depth: 0,
      break_jumps: Vec::new(),
    }
  }

  pub fn compile(mut self) -> Result<Function, InterpretError> {
    self.advance();

    while !self.is_match(TokenType::Eof) {
      self.declaration();
    }

    self.consume(TokenType::Eof, "Expect end of expression.");
    self.end_compiler();

    if self.parser.had_error {
      return Err(InterpretError::CompileError);
    }

    Ok(self.function)
  }

  fn advance(&mut self) {
    self.parser.previous = self.parser.current;

    loop {
      self.parser.current = self.scanner.scan_token();

      if !self.parser.current.has_type(TokenType::Error) {
        break;
      }

      let message = self.parser.current.lexeme();
      self.error_at_current(message);
    }
  }

  fn consume(&mut self, token_type: TokenType, message: &str) {
    if self.parser.current.has_type(token_type) {
      return self.advance();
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
      .function
      .chunk_mut()
      .write(byte, self.parser.previous.line());
  }

  fn emit_bytes(&mut self, byte1: u8, byte2: u8) {
    self.emit_byte(byte1);
    self.emit_byte(byte2);
  }

  #[expect(clippy::cast_possible_truncation)]
  fn emit_loop(&mut self, loop_start: usize) {
    self.emit_byte(OpCode::Loop.into());

    let offset = self.function.chunk().get_count() - loop_start + 2;
    if offset > u16::MAX.into() {
      self.error("Loop body too large.");
    }

    let [hi, lo] = (offset as u16).to_be_bytes();
    self.emit_byte(hi);
    self.emit_byte(lo);
  }

  fn emit_jump(&mut self, instruction: u8) -> usize {
    self.emit_byte(instruction);
    self.emit_byte(u8::MAX);
    self.emit_byte(u8::MAX);
    self.function.chunk().get_count() - 2
  }

  fn emit_return(&mut self) {
    self.emit_byte(OpCode::Return.into());
  }

  fn make_constant(&mut self, value: Value) -> u8 {
    let constant = self.function.chunk_mut().add_constant(value);
    constant.unwrap_or_else(|_| {
      self.error("Too many constants in one chunk.");
      0
    })
  }

  fn emit_constant(&mut self, value: Value) {
    let constant = self.make_constant(value);
    self.emit_bytes(OpCode::Constant.into(), constant);
  }

  #[expect(clippy::cast_possible_truncation)]
  fn patch_jump(&mut self, offset: usize) {
    let jump = self.function.chunk().get_count() - offset - 2;

    if jump > u16::MAX.into() {
      self.error("Too much code to jump over.");
    }

    let [hi, lo] = (jump as u16).to_be_bytes();
    self.function.chunk_mut().write_at(offset, hi);
    self.function.chunk_mut().write_at(offset + 1, lo);
  }

  fn end_compiler(&mut self) {
    self.emit_return();

    #[cfg(all(
      feature = "debug_print_code",
      not(any(debug_assertions, feature = "debug_trace_execution"))
    ))]
    {
      if !self.parser.had_error {
        self
          .function
          .chunk()
          .disassemble_chunk(self.function.name());
      }
    }
  }

  fn begin_scope(&mut self) {
    self.scope_depth += 1;
  }

  fn end_scope(&mut self) {
    self.scope_depth -= 1;

    while !self.locals.is_empty()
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
    let operator_type = self.parser.previous.tk_type();
    let rule = Self::get_rule(operator_type);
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
    match self.parser.previous.tk_type() {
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
    let Ok(value) = self.parser.previous.lexeme().parse::<f64>() else {
      return;
    };
    self.emit_constant(Value::Number(value));
  }

  fn or(&mut self, _can_assign: bool) {
    let else_jump = self.emit_jump(OpCode::JumpIfFalse.into());
    let end_jump = self.emit_jump(OpCode::Jump.into());

    self.patch_jump(else_jump);
    self.emit_byte(OpCode::Pop.into());

    self.parse_precedence(Precedence::Or);
    self.patch_jump(end_jump);
  }

  fn string(&mut self, _can_assign: bool) {
    let lexeme = self.parser.previous.lexeme();
    let constant = self.identifier_constant(&lexeme[1..(lexeme.len() - 1)]);
    self.emit_bytes(OpCode::Constant.into(), constant);
  }

  fn named_variable(&mut self, name: &'src str, can_assign: bool) {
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
    let name = self.parser.previous.lexeme();
    self.named_variable(name, can_assign);
  }

  fn unary(&mut self, _can_assign: bool) {
    let operator_type = self.parser.previous.tk_type();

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
    let can_assign = precedence <= Precedence::Assignment;

    let prefix_rule = Self::get_rule(self.parser.previous.tk_type()).prefix;
    let Some(prefix_rule) = prefix_rule else {
      return self.error("Expect expression.");
    };
    prefix_rule(self, can_assign);

    while precedence <= Self::get_rule(self.parser.current.tk_type()).precedence {
      self.advance();
      let infix_rule = Self::get_rule(self.parser.previous.tk_type()).infix;
      let Some(infix_rule) = infix_rule else {
        return;
      };
      infix_rule(self, can_assign);
    }

    if can_assign && self.is_match(TokenType::Equal) {
      self.error("Invalid assignment target.");
    }
  }

  fn identifier_constant(&mut self, name: &'src str) -> u8 {
    if let Some(&v) = self.string_constants.get(name) {
      return v;
    }

    let index = self.make_constant(Value::string(name));
    self.string_constants.insert(name, index);
    index
  }

  fn resolve_local(&mut self, name: &str) -> Option<u8> {
    for (i, l) in self.locals.iter().enumerate().rev() {
      if l.name == name {
        if l.depth.is_none() {
          self.error("Can't read local variable in its own initializer.");
        }

        return u8::try_from(i).ok();
      }
    }

    None
  }

  fn add_local(&mut self, name: &'src str) {
    if u8::try_from(self.locals.len()).is_err() {
      return self.error("Too many local variables in function.");
    }

    self.locals.push(Local::new(name, None));
  }

  fn declare_variable(&mut self) {
    if self.scope_depth == 0 {
      return;
    }

    let name = self.parser.previous.lexeme();
    if self
      .locals
      .iter()
      .rev()
      .take_while(|l| l.depth.is_none_or(|d| d >= self.scope_depth))
      .any(|l| l.name == name)
    {
      self.error("Already a variable with this name in this scope.");
    }

    self.add_local(name);
  }

  fn parse_variable(&mut self, error_message: &str) -> u8 {
    self.consume(TokenType::Identifier, error_message);

    self.declare_variable();
    if self.scope_depth > 0 {
      return 0;
    }

    let lexeme_str = self.parser.previous.lexeme();
    self.identifier_constant(lexeme_str)
  }

  fn mark_initialised(&mut self) {
    if let Some(local) = self.locals.last_mut() {
      local.depth = Some(self.scope_depth);
    }
  }

  fn define_variable(&mut self, global: u8) {
    if self.scope_depth > 0 {
      return self.mark_initialised();
    }

    self.emit_bytes(OpCode::DefineGlobal.into(), global);
  }

  fn and(&mut self, _can_assign: bool) {
    let end_jump = self.emit_jump(OpCode::JumpIfFalse.into());

    self.emit_byte(OpCode::Pop.into());
    self.parse_precedence(Precedence::And);

    self.patch_jump(end_jump);
  }

  fn get_rule(token_type: TokenType) -> ParseRule<'src> {
    Self::RULES[token_type.idx()]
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

  fn for_statement(&mut self) {
    self.begin_scope();
    self.consume(TokenType::LeftBracket, "Expect '(' after 'for'.");
    if self.is_match(TokenType::Semicolon) {
      // no initialiser
    } else if self.is_match(TokenType::Var) {
      self.var_declaration();
    } else {
      self.expression_statement();
    }

    let surrounding_loop_start = self.innermost_loop_start;
    let surrounding_loop_scope_depth = self.innermost_loop_scope_depth;
    self.innermost_loop_start = Some(self.function.chunk().get_count());
    self.innermost_loop_scope_depth = self.scope_depth;
    self.break_jumps.push(usize::MAX);

    let exit_jump = if self.is_match(TokenType::Semicolon) {
      None
    } else {
      self.expression();
      self.consume(TokenType::Semicolon, "Expect ';' after loop condition.");

      // jump out of the loop if the condition if false
      let res = self.emit_jump(OpCode::JumpIfFalse.into());
      self.emit_byte(OpCode::Pop.into()); // condition

      Some(res)
    };

    if !self.is_match(TokenType::RightBracket) {
      let body_jump = self.emit_jump(OpCode::Jump.into());
      let increment_start = self.function.chunk().get_count();
      self.expression();
      self.emit_byte(OpCode::Pop.into());
      self.consume(TokenType::RightBracket, "Expect ')' after for clauses.");

      if let Some(innermost_loop_start) = self.innermost_loop_start {
        self.emit_loop(innermost_loop_start);
      }
      self.innermost_loop_start = Some(increment_start);
      self.patch_jump(body_jump);
    }

    self.statement();
    if let Some(innermost_loop_start) = self.innermost_loop_start {
      self.emit_loop(innermost_loop_start);
    }
    if let Some(exit_jump) = exit_jump {
      self.patch_jump(exit_jump);
      self.emit_byte(OpCode::Pop.into());
    }
    while let Some(jump) = self.break_jumps.pop() {
      if jump == usize::MAX {
        break;
      }
      self.patch_jump(jump);
    }

    self.innermost_loop_start = surrounding_loop_start;
    self.innermost_loop_scope_depth = surrounding_loop_scope_depth;

    self.end_scope();
  }

  fn if_statement(&mut self) {
    self.consume(TokenType::LeftBracket, "Expect '(' after 'if'.");
    self.expression();
    self.consume(TokenType::RightBracket, "Expect ')' after condition.");

    let then_jump: usize = self.emit_jump(OpCode::JumpIfFalse.into());
    self.emit_byte(OpCode::Pop.into());
    self.statement();

    let else_jump = self.emit_jump(OpCode::Jump.into());

    self.patch_jump(then_jump);
    self.emit_byte(OpCode::Pop.into());

    if self.is_match(TokenType::Else) {
      self.statement();
    }
    self.patch_jump(else_jump);
  }

  fn print_statement(&mut self) {
    self.expression();
    self.consume(TokenType::Semicolon, "Expect ';' after value.");
    self.emit_byte(OpCode::Print.into());
  }

  fn while_statement(&mut self) {
    let loop_start = self.function.chunk().get_count();
    let surrounding_loop_start = self.innermost_loop_start;
    let surrounding_loop_scope_depth = self.innermost_loop_scope_depth;
    self.innermost_loop_start = Some(loop_start);
    self.innermost_loop_scope_depth = self.scope_depth;
    self.break_jumps.push(usize::MAX);

    self.consume(TokenType::LeftBracket, "Expect '(' after 'while'.");
    self.expression();
    self.consume(TokenType::RightBracket, "Expect ')' after condition.");

    let exit_jump = self.emit_jump(OpCode::JumpIfFalse.into());
    self.emit_byte(OpCode::Pop.into());
    self.statement();
    self.emit_loop(loop_start);

    self.patch_jump(exit_jump);
    self.emit_byte(OpCode::Pop.into());
    while let Some(jump) = self.break_jumps.pop() {
      if jump == usize::MAX {
        break;
      }
      self.patch_jump(jump);
    }

    self.innermost_loop_start = surrounding_loop_start;
    self.innermost_loop_scope_depth = surrounding_loop_scope_depth;
  }

  fn continue_statement(&mut self) {
    if self.innermost_loop_start.is_none() {
      return self.error("Can't use 'continue' outside of a loop.");
    }

    self.consume(TokenType::Semicolon, "Expect ';' after 'continue'.");

    // discard any locals created inside the loop
    (0..self
      .locals
      .iter()
      .rev()
      .take_while(|l| l.depth.is_none_or(|d| d > self.innermost_loop_scope_depth))
      .count())
      .for_each(|_| self.emit_byte(OpCode::Pop.into()));

    // jump to the top of current innermost loop
    if let Some(innermost_loop_start) = self.innermost_loop_start {
      self.emit_loop(innermost_loop_start);
    }
  }

  fn break_statement(&mut self) {
    if self.innermost_loop_start.is_none() {
      return self.error("Can't use 'break' outside of a loop.");
    }

    self.consume(TokenType::Semicolon, "Expect ';' after 'break'.");

    // discard any locals created inside the loop
    (0..self
      .locals
      .iter()
      .rev()
      .take_while(|l| l.depth.is_none_or(|d| d > self.innermost_loop_scope_depth))
      .count())
      .for_each(|_| self.emit_byte(OpCode::Pop.into()));

    let jump = self.emit_jump(OpCode::Jump.into());
    self.break_jumps.push(jump);
  }

  fn switch_statement(&mut self) {
    #[derive(PartialEq)]
    enum State {
      BeforeCases,
      BeforeDefault,
      AfterDefault,
    }

    self.consume(TokenType::LeftBracket, "Expect '(' after 'switch'.");
    self.expression();
    self.consume(TokenType::RightBracket, "Expect ')' after value.");
    self.consume(TokenType::LeftBrace, "Expect '{' before switch cases.");

    self.begin_scope();
    self.add_local("");
    self.mark_initialised();

    let mut state = State::BeforeCases;
    let mut case_ends = Vec::new();
    let mut previous_case_skip = None;

    while !self.is_match(TokenType::RightBrace) && !self.parser.current.has_type(TokenType::Eof) {
      if self.is_match(TokenType::Case) || self.is_match(TokenType::Default) {
        let case = self.parser.previous;

        if state == State::AfterDefault {
          self.error("Can't have another case or default after the default case.");
        }

        if state == State::BeforeDefault {
          // at the end of the previous case, jump over the others
          case_ends.push(self.emit_jump(OpCode::Jump.into()));

          // patch its condition to jump to the next case (this one)
          if let Some(skip) = previous_case_skip.take() {
            self.patch_jump(skip);
          }
          self.emit_byte(OpCode::Pop.into());
        }

        if case.has_type(TokenType::Case) {
          state = State::BeforeDefault;

          // see if the case is equal to the value
          self.emit_byte(OpCode::Dup.into());
          self.expression();

          self.consume(TokenType::Colon, "Expect ':' after case value.");

          self.emit_byte(OpCode::Equal.into());
          previous_case_skip = Some(self.emit_jump(OpCode::JumpIfFalse.into()));

          // pop the comparison result
          self.emit_byte(OpCode::Pop.into());
        } else {
          state = State::AfterDefault;
          self.consume(TokenType::Colon, "Expect ':' after default.");
          previous_case_skip = None;
        }
      } else {
        // otherwise, it's a statement inside the current case
        if state == State::BeforeCases {
          self.error("Can't have statements before any case.");
        }
        self.statement();
      }
    }

    // if we ended without a default case, patch its condition jump
    if state == State::BeforeDefault {
      if let Some(skip) = previous_case_skip.take() {
        self.patch_jump(skip);
      }
      self.emit_byte(OpCode::Pop.into());
    }

    // patch all the case jumps to the end
    for x in case_ends {
      self.patch_jump(x);
    }

    self.end_scope();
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
        TokenType::Break,
        TokenType::Continue,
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
    } else if self.is_match(TokenType::For) {
      self.for_statement();
    } else if self.is_match(TokenType::If) {
      self.if_statement();
    } else if self.is_match(TokenType::While) {
      self.while_statement();
    } else if self.is_match(TokenType::LeftBrace) {
      self.begin_scope();
      self.block();
      self.end_scope();
    } else if self.is_match(TokenType::Break) {
      self.break_statement();
    } else if self.is_match(TokenType::Continue) {
      self.continue_statement();
    } else if self.is_match(TokenType::Switch) {
      self.switch_statement();
    } else {
      self.expression_statement();
    }
  }

  fn error_at_current(&mut self, message: &str) {
    let current = self.parser.current;
    self.error_at(&current, message);
  }

  fn error(&mut self, message: &str) {
    let previous = self.parser.previous;
    self.error_at(&previous, message);
  }

  fn error_at(&mut self, token: &Token<'src>, message: &str) {
    if self.parser.panic_mode {
      return;
    }

    self.parser.panic_mode = true;
    eprint!("[line {}] Error", token.line());

    if token.has_type(TokenType::Eof) {
      eprint!(" at end");
    } else if token.has_type(TokenType::Error) {
      // nothing
    } else {
      eprint!(" at '{}'", token.lexeme());
    }

    eprintln!(": {message}");
    self.parser.had_error = true;
  }
}

struct Local<'src> {
  name: &'src str,
  depth: Option<usize>,
}

impl<'src> Local<'src> {
  fn new(name: &'src str, depth: Option<usize>) -> Self {
    Self { name, depth }
  }
}
