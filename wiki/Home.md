# SigmaOS-setsid

Run a program in a new session: setsid(2) with EPERM fork fallback, -f/-w/-c controlling-terminal and status-propagation semantics (util-linux setsid port)

## Overview

`SigmaOS-setsid` — Run a program in a new session: setsid(2) with EPERM fork fallback, -f/-w/-c controlling-terminal and status-propagation semantics (util-linux setsid port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
