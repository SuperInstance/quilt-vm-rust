# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-24

### Added

- Initial crates.io release.
- `QuiltVM` — the 5-opcode virtual machine:
  - `BIND(name, value)` — make a thing
  - `LINK(a, b, type)` — connect things
  - `EFFECT(target, fn, inv)` — reversible transformation
  - `VIEW(target, viewer, projection)` — project for viewer
  - `TICK(dt)` — advance time, process pending I/O
- Type-erased `Thing` storage with `Any` downcasting.
- `quilt-gold` binary demonstrating the VM.
- 8 unit tests, 1 doctest.
- Zero external dependencies.

### Fixed

- Type mismatch in `test_ttrpg_perception_check` (HashMap value type).
- Removed unused import and variable warnings.

[0.1.0]: https://github.com/SuperInstance/quilt-vm-rust/releases/tag/v0.1.0
