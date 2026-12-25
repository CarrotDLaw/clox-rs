mod common;

#[test]
fn cli_for_break_1() {
  common::run_cli_case("tests/lox/for/for_break_1.lox");
}

#[test]
fn cli_for_break_2() {
  common::run_cli_case("tests/lox/for/for_break_2.lox");
}

#[test]
fn cli_for_continue_1() {
  common::run_cli_case("tests/lox/for/for_continue_1.lox");
}

#[test]
fn cli_for_continue_2() {
  common::run_cli_case("tests/lox/for/for_continue_2.lox");
}

#[test]
fn cli_while_break_1() {
  common::run_cli_case("tests/lox/while/while_break_1.lox");
}

#[test]
fn cli_while_break_2() {
  common::run_cli_case("tests/lox/while/while_break_2.lox");
}

#[test]
fn cli_while_continue_1() {
  common::run_cli_case("tests/lox/while/while_continue_1.lox");
}

#[test]
fn cli_while_continue_2() {
  common::run_cli_case("tests/lox/while/while_continue_2.lox");
}
