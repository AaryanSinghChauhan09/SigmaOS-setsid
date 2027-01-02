# SigmaOS-setsid

Run a program in a new session: setsid(2) with EPERM fork fallback, -f/-w/-c controlling-terminal and status-propagation semantics (util-linux setsid port)

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `setsid`, `sigmaos-setsid`, `session-spawn`
- **Depends on:** none declared
- **Test evidence:** `12 tests green; differential vs util-linux 2.41.3 setsid byte-identical stdout/stderr/rc across 15 invocations`
- **Next milestone:** none — flag-complete port

## Overview

`setsid` runs a program in a new session — a faithful port of util-linux
`setsid(1)` (2.41 semantics).

## Usage

```sh
sigmaos-setsid -w make test     # new session, wait, propagate status
sigmaos-setsid -f daemon        # always fork first
sigmaos-setsid -c -w sh         # also adopt the current tty as ctty
```

## Options

| Option | Meaning |
|---|---|
| `-c`, `--ctty` | `TIOCSCTTY` on stdin — make it the controlling terminal |
| `-f`, `--fork` | always fork before `setsid(2)` |
| `-w`, `--wait` | wait for the program; propagate exit status / 128+signal |
| `-h`, `--help` | usage |
| `-V`, `--version` | version |

## Behaviour notes

- `setsid(2)` fails with `EPERM` for process-group leaders; the
  reference (and this port) forks and retries in that case, and `-f`/
  `-w` force a fork unconditionally.
- Option parsing stops at the first operand (no getopt permutation) —
  `setsid echo -w hi` passes `-w hi` to `echo`.
- Exit codes: child's status under `-w` (143 for SIGTERM), `127` when
  the program cannot be found, `126` for other exec failures, `1` for
  usage/`setsid`/ctty errors.
- Without `-w` the parent exits immediately; a later child failure is
  not reported (same as the reference).

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

Differential-tested against util-linux 2.41.3 `setsid`: stdout, stderr
(prog-name normalised) and exit codes match across wait/fork/ctty,
signal, exec-failure and usage paths.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-setsid)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
