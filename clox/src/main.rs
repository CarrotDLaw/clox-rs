use std::env;
use std::fs;
use std::io;
use std::io::Write as _;
use std::process::ExitCode;

use clox::vm::*;

fn main() -> ExitCode {
  let args: Vec<String> = env::args().collect();
  let mut vm = Vm::new();

  match args.len() {
    1 => repl(&mut vm),
    2 => run_file(&mut vm, &args[1]),
    _ => {
      eprintln!("Usage: clox [path]");
      ExitCode::from(64)
    }
  }
}

fn repl(vm: &mut Vm) -> ExitCode {
  loop {
    print!("> ");
    if io::stdout().flush().is_err() {
      break;
    }

    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() || line.is_empty() {
      break;
    }

    let _ = vm.interpret(&line);
  }

  ExitCode::SUCCESS
}

fn run_file(vm: &mut Vm, path: &str) -> ExitCode {
  let bytes = match fs::read_to_string(path) {
    Ok(contents) => contents,
    Err(err) => {
      eprintln!("Error reading file {path}: {err}");
      return ExitCode::from(74);
    }
  };

  if let Err(e) = vm.interpret(&bytes) {
    if e.is_compile_error() {
      return ExitCode::from(65);
    }

    if e.is_runtime_error() {
      return ExitCode::from(70);
    }
  }

  ExitCode::SUCCESS
}
