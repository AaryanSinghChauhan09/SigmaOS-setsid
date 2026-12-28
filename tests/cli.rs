// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-setsid.

use std::process::Command;

fn setsid(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-setsid"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn no_command_fails() {
    let o = setsid(&[]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("no command specified"));
}

#[test]
fn wait_propagates_exit() {
    let o = setsid(&["-w", "sh", "-c", "exit 3"]);
    assert_eq!(o.status.code(), Some(3));
}

#[test]
fn wait_propagates_signal() {
    let o = setsid(&["-w", "sh", "-c", "kill -TERM $$"]);
    assert_eq!(o.status.code(), Some(143));
}

#[test]
fn fork_wait_true() {
    let o = setsid(&["-f", "-w", "true"]);
    assert!(o.status.success());
}

#[test]
fn missing_command_127() {
    let o = setsid(&["-w", "nosuchcmd-xyz"]);
    assert_eq!(o.status.code(), Some(127));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("failed to execute"));
}

#[test]
fn no_permute_after_operand() {
    // `-w` after the command is the command's argument, not ours.
    let o = setsid(&["echo", "-w", "hi"]);
    assert!(o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stdout), "-w hi\n");
}

#[test]
fn bad_option_fails() {
    let o = setsid(&["--bogus"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("unrecognized option"));
}

#[test]
fn help_and_version() {
    let h = setsid(&["--help"]);
    assert!(h.status.success());
    assert!(String::from_utf8_lossy(&h.stdout).contains("Usage:"));
    let v = setsid(&["--version"]);
    assert!(v.status.success());
    assert_eq!(
        String::from_utf8_lossy(&v.stdout).trim(),
        "setsid from util-linux 2.41.3"
    );
}

#[test]
fn new_session_id() {
    // Child's SID equals its own PID inside the new session.
    let o = setsid(&[
        "-w",
        "sh",
        "-c",
        "test \"$(ps -o sid= -p $$ | tr -d ' ')\" = \"$$\"",
    ]);
    assert!(
        o.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}
