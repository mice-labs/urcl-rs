//! Test of `urcl::CommandLine::from_env`, which exists only on Unix: it keeps the program and
//! the Arguments of a process started with both. A process started with no tokens is not
//! covered.

#![cfg(unix)]

use std::{
    env,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

use urcl::CommandLine;

const IN_CHILD: &str = "URCL_TEST_FROM_ENV_IN_CHILD";
const PROGRAM: &str = "snailbox";
// The test harness of the child reads these too, so they must be ones it accepts. None is a
// filter, so the child cannot skip the test and pass.
const ARGUMENTS: [&str; 2] = ["--test-threads=1", "--nocapture"];

#[test]
fn from_env_keeps_the_program_and_the_arguments_of_the_process() {
    if env::var_os(IN_CHILD).is_some() {
        // `Debug` shows the tokens without `parse`, which these Arguments, having no Action,
        // do not pass.
        assert_eq!(
            format!("{:?}", CommandLine::from_env()),
            format!("{:?}", CommandLine::new(PROGRAM, ARGUMENTS)),
        );
        return;
    }

    let child = Command::new(env::current_exe().unwrap())
        .arg0(PROGRAM)
        .args(ARGUMENTS)
        .env(IN_CHILD, "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(
        child.status.success(),
        "{}{}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr),
    );
}
