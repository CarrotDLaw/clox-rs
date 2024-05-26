use std::{
  env::args,
  fs::read_to_string,
  io::{self, stdin, stdout, Write},
  process::exit,
};

use clox::vm::*;

fn main() {
  let args = args().collect::<Vec<String>>();
  let mut vm = VM::new();

  match args.len() {
    1 => {
      repl(&mut vm);
    }
    2 => {
      run_file(&mut vm, &args[1]).ok();
      eprintln!("Error reading file {}.", args[1]);
      exit(74);
    }
    _ => {
      eprintln!("Usage: clox [path]");
      exit(64);
    }
  }
}

fn repl(vm: &mut VM) {
  loop {
    print!("> ");
    if stdout().flush().is_err() {
      break;
    }

    let mut line = String::new();
    if stdin().read_line(&mut line).is_err() || line.is_empty() {
      break;
    }

    vm.interpret(&line).ok();
  }
}

fn run_file(vm: &mut VM, path: &str) -> io::Result<()> {
  let bytes = read_to_string(path)?;

  if let Err(e) = vm.interpret(&bytes) {
    if e.is_compile_error() {
      exit(65);
    }

    if e.is_runtime_error() {
      exit(70);
    }
  }

  exit(0);
}
