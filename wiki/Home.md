# SigmaOS-acct

This crate is currently an empty no_std library scaffold. It contains no account database, user/group management, or acct command implementation. The existing test module only checks basic Rust arithmetic and does not validate account functionality.

## Overview

`SigmaOS-acct` — Provides process accounting functionality for tracking system usage, including command execution, resource consumption, and user activity. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-acct` provides process accounting used by Debian-track system accounting flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-acct`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] acct output format matches Debian `acct`/`sa` reference behavior on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `acct`/`sa` stable releases and backport safe accounting semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every acct flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run acct tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible accounting-record output for deterministic system-usage fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
