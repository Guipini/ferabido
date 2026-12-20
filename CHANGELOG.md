# Changelog

All notable changes to Ferabido are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/). All crates
of the workspace share one version.

## [Unreleased]

## [0.1.1] - 2026-12-20

### Added

- `ferabido setup --as-git`: makes Ferabido the `git` in `PATH` with links
  next to the binary (`git`, `git-upload-pack`, `git-receive-pack`,
  `git-upload-archive`), never replacing a git that is not Ferabido.
  `--ask` shows the git in use and asks first, `--status` reports,
  `--undo` goes back to the previous git. See docs/as-git.md.
- Prebuilt binaries for Windows on ARM64 (`aarch64-pc-windows-msvc`).
- One-line installers on ferabido.org: `install.sh` for Linux and macOS,
  `install.ps1` for Windows.

### Fixed

- Windows: the installation of Git for Windows (its configuration and its
  Git Credential Manager) is also found in its standard locations when it
  is not in `PATH`.

## [0.1.0] - 2026-12-20

The first release of Ferabido, a Git-compatible version control system
written in Rust.

### Added

- The `ferabido` program: a drop-in replacement for the `git` command line,
  client and server side, tested against the test suite of Git 2.56.1
  (34,429 of 34,429 valid cases pass on Linux with every git call running
  Ferabido). 149 of Git's 161 commands are native; the legacy bridges and
  GUIs are handed to the installed originals. The program also answers to
  the short name `fer`.
- Ferabido-only modes: `ferabido.correctness` and `ferabido.performance`.
- The library `ferabido` (package `ferabido-lib`), in an early stage.
- Prebuilt binaries for Linux (x86_64, aarch64), macOS (Apple silicon,
  Intel) and Windows (x86_64). Linux is fully verified; Windows and macOS
  are being verified (see docs/platforms.md).

[Unreleased]: https://github.com/ferabido/ferabido/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/ferabido/ferabido/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ferabido/ferabido/releases/tag/v0.1.0
