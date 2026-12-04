use std::io::Write;
use std::process::{Command, Stdio};

pub fn run_day(binary: &str, input: &str) -> String {
    let mut child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("failed to start {binary}: {error}"));

    child
        .stdin
        .take()
        .expect("expected piped stdin")
        .write_all(input.as_bytes())
        .expect("failed to write puzzle input");

    let output = child.wait_with_output().expect("failed to wait for puzzle");
    assert!(
        output.status.success(),
        "{binary} exited with {} for {input:?}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("expected UTF-8 puzzle output")
}
