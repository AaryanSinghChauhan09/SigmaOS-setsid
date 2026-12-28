// SPDX-License-Identifier: GPL-3.0-or-later
//! setsid — run a program in a new session.
//!
//! Faithful port of util-linux `setsid(1)` semantics:
//!
//! - `setsid(2)` creates a new session; it fails with `EPERM` when the
//!   caller is already a process-group leader, in which case the
//!   reference forks and retries in the child.
//! - `-f`/`--fork` always forks first.
//! - `-w`/`--wait` waits for the program and propagates its exit
//!   status (128+signal when signaled).
//! - `-c`/`--ctty` makes the current terminal the controlling terminal
//!   of the new session (`TIOCSCTTY` on stdin).
//! - Without `-w` the parent exits immediately after spawning.

#![warn(missing_docs)]

use std::ffi::CString;
use std::io;

/// Options for [`run`].
#[derive(Debug, Clone, Default)]
pub struct Opts {
    /// `-c`/`--ctty`: set the controlling terminal to the current one.
    pub ctty: bool,
    /// `-f`/`--fork`: always fork.
    pub fork: bool,
    /// `-w`/`--wait`: wait for the program and propagate its status.
    pub wait: bool,
}

/// `true` when the current process is a process-group leader
/// (i.e. `setsid(2)` would fail with `EPERM`).
pub fn is_group_leader() -> bool {
    unsafe { libc::getpid() == libc::getpgrp() }
}

/// Call `setsid(2)`; returns the raw errno on failure.
/// Success yields the new session id (the caller's pid), `-1` on error.
pub fn setsid_call() -> Result<(), i32> {
    let rc = unsafe { libc::setsid() };
    if rc >= 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error().raw_os_error().unwrap_or(-1))
    }
}

/// `TIOCSCTTY` on the given fd — makes it the controlling terminal.
pub fn set_controlling_tty(fd: i32) -> Result<(), i32> {
    let rc = unsafe { libc::ioctl(fd, libc::TIOCSCTTY as _, 0) };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error().raw_os_error().unwrap_or(-1))
    }
}

/// Errors produced before exec.
#[derive(Debug)]
pub enum RunError {
    /// `fork(2)` failed.
    ForkFailed(i32),
    /// `setsid(2)` failed even after forking.
    SetsidFailed(i32),
    /// `-c` requested but `TIOCSCTTY` failed.
    CttyFailed(i32),
}

/// Execute `prog` with `args` in a new session per `opts`.
///
/// This function only returns in the parent; the child path ends in
/// `execvp` (or `_exit` on error). The return value is the exit status
/// `setsid` itself should report: 0 when not waiting, the child's
/// status when `-w`, or the pre-exec error code.
///
/// In a library context `fork` is used exactly like the reference:
/// the child never returns to Rust code after `exec`.
pub fn run(opts: &Opts, prog: &str, args: &[String]) -> i32 {
    let need_fork = opts.fork || opts.wait || is_group_leader();
    if !need_fork {
        // Try in-process first (the common case).
        match session_setup(opts) {
            Ok(()) => return exec_or_report(prog, args),
            Err((msg, code)) => {
                if code >= 0 {
                    eprintln!("{msg}");
                    return code;
                }
                // EPERM: became a group leader — fall through to fork.
            }
        }
    }

    match unsafe { libc::fork() } {
        -1 => {
            eprintln!(
                "setsid: fork failed: {}",
                errno_str(io::Error::last_os_error().raw_os_error().unwrap_or(-1))
            );
            1
        }
        0 => {
            // Child: new session, optional ctty, exec.
            child_setup(opts);
            exec_or_report(prog, args)
        }
        pid => {
            if !opts.wait {
                return 0;
            }
            wait_status(pid)
        }
    }
}

/// setsid(2) + optional TIOCSCTTY. Returns Err((message, code)) —
/// the message is already fully formatted for stderr.
fn session_setup(opts: &Opts) -> Result<(), (String, i32)> {
    if let Err(e) = setsid_call() {
        if e == libc::EPERM {
            // Caller became a group leader: signal caller to fork.
            return Err((String::new(), -1));
        }
        return Err((format!("setsid: failed to setsid: {}", errno_str(e)), 1));
    }
    if opts.ctty {
        // util-linux calls TIOCSCTTY on stdin (fd 0).
        if let Err(e) = set_controlling_tty(0) {
            return Err((
                format!(
                    "setsid: failed to set the controlling terminal: {}",
                    errno_str(e)
                ),
                1,
            ));
        }
    }
    Ok(())
}

fn child_setup(opts: &Opts) {
    match session_setup(opts) {
        Ok(()) => {}
        Err((msg, code)) => {
            if !msg.is_empty() {
                eprintln!("{msg}");
            }
            unsafe { libc::_exit(if code < 0 { 1 } else { code }) };
        }
    }
}

fn exec_or_report(prog: &str, args: &[String]) -> i32 {
    let c_prog = match CString::new(prog) {
        Ok(c) => c,
        Err(_) => {
            eprintln!("setsid: invalid program name");
            return 126;
        }
    };
    let c_args: Vec<CString> = args
        .iter()
        .map(|a| CString::new(a.as_bytes()).unwrap_or_default())
        .collect();
    let mut c_argv: Vec<*const libc::c_char> = std::iter::once(c_prog.as_ptr())
        .chain(c_args.iter().map(|a| a.as_ptr()))
        .collect();
    c_argv.push(std::ptr::null());
    unsafe {
        libc::execvp(c_prog.as_ptr(), c_argv.as_ptr());
    }
    let e = io::Error::last_os_error().raw_os_error().unwrap_or(-1);
    eprintln!("setsid: failed to execute {}: {}", prog, errno_str(e));
    let code = if e == libc::ENOENT { 127 } else { 126 };
    unsafe { libc::_exit(code) };
}

fn wait_status(pid: libc::pid_t) -> i32 {
    let mut status = 0;
    loop {
        let r = unsafe { libc::waitpid(pid, &mut status, 0) };
        if r < 0 {
            let e = io::Error::last_os_error().raw_os_error().unwrap_or(-1);
            if e == libc::EINTR {
                continue;
            }
            eprintln!("setsid: waitpid failed: {}", errno_str(e));
            return 1;
        }
        break;
    }
    if libc::WIFEXITED(status) {
        libc::WEXITSTATUS(status)
    } else if libc::WIFSIGNALED(status) {
        128 + libc::WTERMSIG(status)
    } else {
        1
    }
}

fn errno_str(e: i32) -> String {
    // strerror_r via io::Error display minus the "(os error N)" suffix.
    let s = io::Error::from_raw_os_error(e).to_string();
    s.find(" (os error ")
        .map(|p| s[..p].to_string())
        .unwrap_or(s)
}

/// `true` when `prog` contains no `/` and thus needs PATH search
/// (execvp handles PATH internally; kept for API consumers).
pub fn uses_path_search(prog: &str) -> bool {
    !prog.contains('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_leader_check_runs() {
        // In the test harness we are not a group leader normally.
        let _ = is_group_leader();
    }

    #[test]
    fn errno_str_strips_os_error() {
        assert_eq!(errno_str(libc::ENOENT), "No such file or directory");
        assert!(!errno_str(libc::EPERM).contains("os error"));
    }

    #[test]
    fn path_search_detection() {
        assert!(uses_path_search("true"));
        assert!(!uses_path_search("/bin/true"));
        assert!(!uses_path_search("./x"));
    }
}
