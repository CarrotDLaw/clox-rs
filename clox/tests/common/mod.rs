use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process;

#[expect(clippy::expect_used, clippy::unwrap_used)]
pub fn run_cli_case<T: AsRef<Path>>(lox_path: T) {
  let lox_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(lox_path);
  let bin = env!("CARGO_BIN_EXE_clox");
  let output = process::Command::new(bin)
    .arg(&lox_path)
    .output()
    .expect("failed to execute clox binary");

  let actual_out = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
  let actual_err = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
  let code = output.status.code().unwrap_or(-1);

  let err_path = lox_path.with_extension("err");
  let out_path = lox_path.with_extension("out");

  if err_path.exists() {
    assert!(
      !output.status.success(),
      "expected failure for {}",
      lox_path.display()
    );
    let expected_err = fs::read_to_string(&err_path).unwrap().replace("\r\n", "\n");
    for line in expected_err.lines().filter(|l| !l.is_empty()) {
      assert!(
        actual_err.contains(line),
        "{}: missing {line:?} in stderr:\n{actual_err}",
        lox_path.display()
      );
    }
    return;
  }

  assert!(
    output.status.success(),
    "{}: exited with {code}\nstderr:\n{actual_err}",
    lox_path.display()
  );

  if env::var_os("BLESS").as_deref() == Some(OsStr::new("1")) {
    fs::write(&out_path, &actual_out).unwrap();
    return;
  }

  let expected_out = fs::read_to_string(&out_path).unwrap().replace("\r\n", "\n");
  assert_eq!(actual_out, expected_out, "case: {}", lox_path.display());
}
