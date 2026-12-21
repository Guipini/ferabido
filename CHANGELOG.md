# Changelog

All notable changes to Ferabido are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/). All crates
of the workspace share one version.

## [Unreleased]

### Fixed

- `pull` and `fetch` in large repositories: the check for new submodule
  commits is skipped when no submodule is configured (as git does), diffs
  merges as a combined diff (a gitlink counts only where it differs from
  every parent, as in git) and looks tree entries up by name instead of
  searching each directory. On nixpkgs, `pull --ff-only` 200 commits behind
  went from 23 s to 3 s (git: 3.6 s).
- `pull` no longer computes the merge base twice to tell that a
  fast-forward is not "already up to date", and `merge` reuses merge bases
  it computed for the same commits.
- `merge` (and so `pull`) in large work trees: the index refresh before
  the merge looks at the files on several threads (`core.preloadIndex`),
  and the new index is built without growing and re-sorting it entry by
  entry. On winget-pkgs (545,000 files), a fast-forward merge went from
  4.8 s to 1.0 s (git: 0.85 s).
- Index entries share their path between copies, and the in-process
  "up to date" marks share it too: a merge copies every entry it keeps
  and marks every file it refreshed, and both used to copy each path
  again. A fast-forward merge on winget-pkgs needs 650 MB instead of
  810 MB, which also saves time where memory is tight.
- `merge` (and so `pull`) in large work trees no longer uses transparent
  huge pages once the threaded refresh starts (as `status` already did):
  with little free memory they cost compaction and reclaim. Rebuilding
  the index after the merge checks file/directory conflicts in one pass
  instead of one search per directory, and reading an index hashes each
  entry's stat data word-wise. On a GitHub runner (4 CPUs), `pull
  --ff-only` on winget-pkgs went from 1.52x git's time to 0.93x.

## [0.1.2] - 2026-12-20

### Added

- `ferabido setup --credential-manager`: installs Git Credential Manager
  3.0.2 (checked by SHA-256) and makes it the credential helper when none
  is set; `--status` and `--undo` as for `--as-git`. See docs/as-git.md.
- On Windows, a sign-in that fails because no credential helper is set up
  suggests `ferabido setup --credential-manager`.

### Fixed

- Windows without Git for Windows: a credential helper given as a plain
  command (a path and arguments) runs without `sh.exe`.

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

[Unreleased]: https://github.com/ferabido/ferabido/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/ferabido/ferabido/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/ferabido/ferabido/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ferabido/ferabido/releases/tag/v0.1.0
