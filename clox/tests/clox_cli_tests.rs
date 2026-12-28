mod common;

mod block {
  use super::*;

  #[test]
  fn cli_block_empty() {
    common::run_cli_case("tests/lox/block/block_empty.lox");
  }

  #[test]
  fn cli_block_err_duplicate_local() {
    common::run_cli_case("tests/lox/block/block_err_duplicate_local.lox");
  }

  #[test]
  fn cli_block_err_self_init() {
    common::run_cli_case("tests/lox/block/block_err_self_init.lox");
  }

  #[test]
  fn cli_block_shadowing() {
    common::run_cli_case("tests/lox/block/block_shadowing.lox");
  }
}

#[test]
fn cli_for_basic() {
  common::run_cli_case("tests/lox/for/for_basic.lox");
}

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
fn cli_for_existing_var_init() {
  common::run_cli_case("tests/lox/for/for_existing_var_init.lox");
}

#[test]
fn cli_for_no_clauses() {
  common::run_cli_case("tests/lox/for/for_no_clauses.lox");
}

#[test]
fn cli_for_scope_shadow() {
  common::run_cli_case("tests/lox/for/for_scope_shadow.lox");
}

#[test]
fn cli_if_dangling_else() {
  common::run_cli_case("tests/lox/if/if_dangling_else.lox");
}

#[test]
fn cli_if_else() {
  common::run_cli_case("tests/lox/if/if_else.lox");
}

#[test]
fn cli_if_else_if() {
  common::run_cli_case("tests/lox/if/if_else_if.lox");
}

#[test]
fn cli_if_false_no_else() {
  common::run_cli_case("tests/lox/if/if_false_no_else.lox");
}

#[test]
fn cli_if_true() {
  common::run_cli_case("tests/lox/if/if_true.lox");
}

#[test]
fn cli_switch_1() {
  common::run_cli_case("tests/lox/switch/switch_1.lox");
}

#[test]
fn cli_switch_4() {
  common::run_cli_case("tests/lox/switch/switch_4.lox");
}

#[test]
fn cli_switch_case_local_var() {
  common::run_cli_case("tests/lox/switch/switch_case_local_var.lox");
}

#[test]
fn cli_switch_default() {
  common::run_cli_case("tests/lox/switch/switch_default.lox");
}

#[test]
fn cli_switch_duplicate_case() {
  common::run_cli_case("tests/lox/switch/switch_duplicate_case.lox");
}

#[test]
fn cli_switch_empty() {
  common::run_cli_case("tests/lox/switch/switch_empty.lox");
}

#[test]
fn cli_switch_err_case_after_default() {
  common::run_cli_case("tests/lox/switch/switch_err_case_after_default.lox");
}

#[test]
fn cli_switch_err_stmt_before_case() {
  common::run_cli_case("tests/lox/switch/switch_err_stmt_before_case.lox");
}

#[test]
fn cli_switch_nested() {
  common::run_cli_case("tests/lox/switch/switch_nested.lox");
}

#[test]
fn cli_switch_no_default_no_match() {
  common::run_cli_case("tests/lox/switch/switch_no_default_no_match.lox");
}

#[test]
fn cli_switch_strict_equality() {
  common::run_cli_case("tests/lox/switch/switch_strict_equality.lox");
}

#[test]
fn cli_switch_string_expr() {
  common::run_cli_case("tests/lox/switch/switch_string_expr.lox");
}

#[test]
fn cli_while_basic() {
  common::run_cli_case("tests/lox/while/while_basic.lox");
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

#[test]
fn cli_while_err_break_outside() {
  common::run_cli_case("tests/lox/while/while_err_break_outside.lox");
}

#[test]
fn cli_while_err_continue_outside() {
  common::run_cli_case("tests/lox/while/while_err_continue_outside.lox");
}

#[test]
fn cli_while_false_condition() {
  common::run_cli_case("tests/lox/while/while_false_condition.lox");
}
