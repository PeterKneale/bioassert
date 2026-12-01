//! Helpers shared by the integration test targets, each of which runs the compiled binary.
#![allow(dead_code)]

use std::path::Path;
use std::process::{Command, Output};

/// The fixture root; the cli, engine and suggest targets run the binary from here.
pub const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/resources");

/// The binary, working in `dir` so fixture paths can be relative.
pub fn bioassert(dir: impl AsRef<Path>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bioassert"));
    command.current_dir(dir);
    command
}

/// Runs the binary in `dir` with color off, so output matches the plain text exactly.
pub fn exec(dir: impl AsRef<Path>, args: &[&str]) -> Output {
    bioassert(dir)
        .arg("--color=never")
        .args(args)
        .output()
        .expect("failed to run bioassert")
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}
