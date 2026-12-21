# Changelog

## Unreleased

### Added

- Add serde persistence + full accounting CLI; enforce max_records cap (2026-12-07, `9a9a09d`)

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `894d549`)
- replace panicking duration_since unwraps with unwrap_or_default (2026-12-08, `60073c5`)

### Changed

- mechanical clippy fixes (2026-12-07, `cc7db8b`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `17fff9b`)
