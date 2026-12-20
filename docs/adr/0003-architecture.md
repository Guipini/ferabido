# ADR 0003: Architecture — crate layout, errors, I/O model

Status: accepted (2026-11-12) · Issue #4

## Crate layout

One library crate per subsystem, the binary only parses arguments and
dispatches.

| Crate | Responsibility |
|---|---|
| `ferabido-hash` | Object ids, SHA-1 (collision detecting), SHA-256 |
| `ferabido-object` | Parse/serialize blob, tree, commit, tag |
| `ferabido-odb` | Object database: loose objects, alternates, lookup across packs |
| `ferabido-pack` | Pack/idx read and write, deltas, midx, bitmaps |
| `ferabido-commitgraph` | Commit-graph files and chains, changed-path Bloom filters (#22; split from `ferabido-pack` because writing needs commit and tree parsing) |
| `ferabido-config` | Config files, includes, scopes |
| `ferabido-refs` | Loose/packed refs, reftable, reflog, transactions |
| `ferabido-repo` | Repository discovery, layout, extensions; ties the above together |
| `ferabido-revwalk` | Revision syntax, rev-list walking |
| `ferabido-index` | Index file format |
| `ferabido-worktree` | Status, checkout, ignore, attributes, filters |
| `ferabido-diff` | Diff algorithms and output formats |
| `ferabido-merge` | Three-way merge, merge-file, sequencer |
| `ferabido-protocol` | pkt-line, capabilities, protocol v0/v1/v2 |
| `ferabido-transport` | file, SSH, smart HTTP, credentials |
| `ferabido-http` | Smart HTTP client: HTTP/1.1 on rustls, `http.*` config, implements the `ferabido-transport` trait (#162) |
| `ferabido-server` | upload-pack, receive-pack, http-backend (M5) |
| `ferabido-cli` | The `ferabido` binary |

Infrastructure crates added in wave 1 (2026-11-12):

| Crate | Responsibility |
|---|---|
| `ferabido-options` | parse-options-compatible option parser |
| `ferabido-fs` | Lock files, temp files, atomic replacement, signal cleanup |
| `ferabido-trace` | `GIT_TRACE*` output |
| `ferabido-date` | Date parsing and formatting |
| `ferabido-bstr` | Byte strings that are not UTF-8 (ref names, arguments) carried losslessly in `String` (#214) |
| `ferabido-difftest` | Differential test helper (dev only, not published) |
| `ferabido-simcheck` | Similarity check against git's source (CI only, not published) |
| `ferabido-test-tool` | MIT replacements for `test-tool` internals (tests only, not published) |

Library API (added 2026-11-26, [ADR 0005](0005-library-api.md)):

| Crate | Responsibility |
|---|---|
| `ferabido` | The facade for Rust programs: `Repository` and a few value types over the crates above |
| `ferabido-porcelain` | The operations moved out of `ferabido-cli` (created by step 2 of ADR 0005) |

Crates are created when the first issue needs them, not up front.
Dependencies point downwards only (hash → object → odb/pack → repo → …).

## Errors

- Library crates: typed errors with `thiserror`, no panics on bad input
  (corrupt repositories are normal input).
- CLI: maps errors to git's exact messages and exit codes
  (`fatal:` = 128, usage = 129, ...).

## I/O model

- Client side: synchronous I/O, parallelism with threads (`std::thread`,
  `rayon` where useful). No async runtime in core crates.
- Server side (M5): decided in a separate ADR when E8 starts.

## Other rules

- MSRV = `rust-version` in the workspace `Cargo.toml`.
- `unsafe` only for memory mapping and minimal OS signal/fd FFI (e.g. resetting
  SIGPIPE, writing to a user-given fd), isolated and commented. Prefer safe
  wrappers such as `rustix` where they exist. (Amended 2026-11-12.)
- Object ids generic over the hash algorithm from the start (SHA-256 later).
- Every user-visible output must be byte-identical to git (checked by the
  conformance suite).
