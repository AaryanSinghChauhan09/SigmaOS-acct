# SigmaOS-acct

This crate is currently an empty no_std library scaffold. It contains no account database, user/group management, or acct command implementation. The existing test module only checks basic Rust arithmetic and does not validate account functionality.

## Overview

`SigmaOS-acct` is a SigmaOS component repository. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
