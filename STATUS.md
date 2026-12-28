# STATUS — SigmaOS-setsid

## Maturity

Beta — implemented, tested, oracle-verified.

## What works

- `setsid(2)` session creation with EPERM→fork fallback, `-f` forced
  fork, `-w` waitpid status propagation (exit code / 128+signal),
  `-c` `TIOCSCTTY` controlling-terminal adoption, `execvp` PATH search.
- util-linux-faithful diagnostics: `no command specified`,
  `unrecognized option`, `failed to execute …`,
  `failed to set the controlling terminal`, `Try 'setsid --help'`.
- Non-permuting option parsing (stops at first operand), matching the
  reference's getopt behaviour.

## Verification

- 3 lib + 9 CLI tests green; clippy `-D warnings` + fmt clean.
- Differential vs `/usr/bin/setsid` (util-linux 2.41.3): identical
  stdout/stderr/rc on 15 invocations including `-w` exit/signal
  propagation, `-f`, `-c` ENOTTY failure, exec 127/126, usage errors,
  and operand-permutation edge cases.

## Known limits

- `-c` always uses fd 0 for `TIOCSCTTY` (same as reference).
- `-V` prints SigmaOS branding rather than the util-linux version
  string (intentional identity difference).
