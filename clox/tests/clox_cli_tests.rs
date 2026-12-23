use std::path::Path;

mod common;

#[test]
fn cli_for_continue_1() {
  common::run_cli_case(Path::new("tests/lox/for/for_continue_1.lox"));
}

#[test]
fn cli_for_continue_2() {
  common::run_cli_case(Path::new("tests/lox/for/for_continue_2.lox"));
}

#[test]
fn cli_while_continue_1() {
  common::run_cli_case(Path::new("tests/lox/while/while_continue_1.lox"));
}

#[test]
fn cli_while_continue_2() {
  common::run_cli_case(Path::new("tests/lox/while/while_continue_2.lox"));
}
