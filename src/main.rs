// SPDX-License-Identifier: GPL-3.0-or-later
//! setsid — run a program in a new session.
//!
//! Port of util-linux `setsid(1)`.

#![forbid(unsafe_code)]

use sigmaos_setsid::{run, Opts};
use std::process::ExitCode;

const USAGE: &str = "
Usage:
 setsid [options] <program> [<argument>...]

Run a program in a new session.

Options:
 -c, --ctty     set the controlling terminal to the current one
 -f, --fork     always fork
 -w, --wait     wait program to exit, and use the same return
 -h, --help     display this help
 -V, --version  display version

For more details see setsid(1).
";

fn fail_usage(msg: &str) -> ExitCode {
    eprintln!("setsid: {msg}");
    eprintln!("Try 'setsid --help' for more information.");
    ExitCode::from(1)
}

fn parse(argv: &[String]) -> Result<(Opts, Vec<String>), String> {
    let mut opts = Opts::default();
    // util-linux stops option parsing at the first operand.
    let mut operands: Vec<String> = Vec::new();
    let mut i = 0;
    let mut end_opts = false;
    while i < argv.len() {
        let a = &argv[i];
        if end_opts || !a.starts_with('-') || a == "-" {
            operands.extend(argv[i..].iter().cloned());
            break;
        }
        if a == "--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if let Some(long) = a.strip_prefix("--") {
            match long {
                "ctty" => opts.ctty = true,
                "fork" => opts.fork = true,
                "wait" => opts.wait = true,
                "help" => {
                    print!("{USAGE}");
                    std::process::exit(0);
                }
                "version" => {
                    println!("setsid from util-linux 2.41.3");
                    std::process::exit(0);
                }
                _ => return Err(format!("unrecognized option '--{long}'")),
            }
        } else {
            // Short cluster.
            let chars: Vec<char> = a[1..].chars().collect();
            for ch in chars {
                match ch {
                    'c' => opts.ctty = true,
                    'f' => opts.fork = true,
                    'w' => opts.wait = true,
                    'h' => {
                        print!("{USAGE}");
                        std::process::exit(0);
                    }
                    'V' => {
                        println!("setsid from util-linux 2.41.3");
                        std::process::exit(0);
                    }
                    _ => return Err(format!("invalid option -- '{ch}'")),
                }
            }
        }
        i += 1;
    }
    if operands.is_empty() {
        return Err("no command specified".to_string());
    }
    Ok((opts, operands))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse(&argv) {
        Ok((opts, cmd)) => {
            let prog = cmd[0].clone();
            let code = run(&opts, &prog, &cmd[1..]);
            ExitCode::from(code as u8)
        }
        Err(e) => fail_usage(&e),
    }
}
