# Benchmarks: ferabido vs. git

A hyperfine-based suite that runs the same operations with ferabido and with the
reference git on real repositories and records wall time, CPU time and peak
memory (issue #77). It runs on GitHub, on request: **Actions → Run benchmark →
Run workflow** (`.github/workflows/run-benchmark.yml`). The result goes to the
branch `bench-results` (`latest.json`), which ferabido.org shows.

The repositories (`repos.tsv`, each pinned to one commit so that the numbers
stay comparable):

| Repository | Why |
|---|---|
| git | the reference project itself, a mid-sized history |
| linux | many merges and a wide history graph: log, merge-base, commit-graph |
| nixpkgs | a long history and a huge work tree (over 40,000 directories): status, index, diff-tree |
| homebrew-core | very many tiny commits on many small files: revision walks, pack efficiency |
| winget-pkgs | the same, with even more files |

chromium (the largest history and the most data) is left out for now: about
67 GB do not fit a standard GitHub runner.

| Path | Contents |
|---|---|
| `repos.tsv` | The repositories, their URLs and pins |
| `fetch-repos.sh` | Fetches the pinned history of each repository as `<name>.git` |
| `run.sh` | Driver: setup, one validation run per tool, hyperfine timing, result JSON |
| `merge.sh` | Merges the results of several jobs into one |
| `scenarios.sh` | The scenarios and the per-repository parameters (ranges, files, patterns) |
| `render.sh` | Renders a result JSON as a Markdown table |
| `lib/prep.sh` | Untimed preparation steps (fresh copies, reset or dirty worktrees) |
| `results/<version>.json`, `.md` | Results per version |

## On GitHub

The workflow builds ferabido from the chosen branch and git 2.56.1 from its
release tarball, then runs one job per repository and scenario group (`read`,
`write`, `pack`) on a standard runner (4 CPUs, 16 GB), so that each stays within
the six hours of a job; git and ferabido always run on the same runner. Inputs:
repositories, groups, runs per scenario, and whether to publish. A push to a
branch `bench-test/...` runs git.git once as a test of the workflow.

The website takes `latest.json` from `bench-results` with its nightly build, or
at once when the repository secret `WEBSITE_DISPATCH_TOKEN` (a token that may
start workflows in ferabido/website) is set.

## Running locally

Requirements: `hyperfine`, `jq`, GNU `time` (`/usr/bin/time`), bash, coreutils,
and disk for the repositories (linux alone about 6 GB) and their worktrees.

```sh
bench/fetch-repos.sh --git /path/to/git-2.56.1/bin/git --dir ~/bench/repos git linux

cargo build --release -p ferabido
bench/run.sh --repos ~/bench/repos --ferabido target/release/ferabido \
    --git /path/to/git-2.56.1/bin/git --ferabido-commit "$(git rev-parse HEAD)" \
    --label v0.1.0 --out bench/results/v0.1.0.json
```

`--only` takes a comma-separated list of scenario names or `<scenario>/<repo>`
items (regexes, matched whole), `--repo-list` selects repositories;
`bench/run.sh --help` lists all options.

## Re-measuring a performance fix (ferabido only)

A fix is measured on ferabido alone; the git side of each scenario comes from a
stored full run (`--baseline`), so the table still shows git, ferabido and the
ratio. Run it on the same machine as the baseline, with the same repositories
and work directory (setup then only resets the existing worktrees):

```sh
cargo build --release -p ferabido
bench/run.sh --tool ferabido --baseline bench/results/main-4b31a34.json \
    --only fetch-noop,status-clean,status-dirty \
    --repos ~/bench/repos --work ~/bench/work --git ~/bench/git-2.56.1/bin/git \
    --ferabido target/release/ferabido --ferabido-commit "$(git rev-parse HEAD)" \
    --check ~/bench/check.sh --out bench/results/fix-<topic>.json
```

Each result file keeps its raw hyperfine and validation data in
`<work>/raw/<result name>/`, so a re-run never overwrites the baseline's.

## Method

- Both tools run in the same isolated environment: own `HOME` with a small
  `.gitconfig` (`gc.auto=0`, `maintenance.auto=false`), `GIT_CONFIG_NOSYSTEM=1`,
  `LC_ALL=C`, fixed author/committer identity and dates. The reference git's
  `bin/` comes first in `PATH`, so helpers that either tool spawns (for example
  `git-upload-pack` behind a local fetch) are the same.
- Setup (with the reference git): three worktree clones per repository: a
  clean one for read-only scenarios, a dirty one (`--dirty-files` modified
  files plus as many untracked files), and one that mutating scenarios reset
  before every run. The source repositories are made read-only; copies for
  `repack`/`gc` are hard-linked.
- Each scenario first runs once per tool untimed: exit status, a checksum of
  stdout (the table flags "output differs"), and peak RSS via `/usr/bin/time -v`.
  A failing ferabido is reported in the table and under "Failures" instead of timed.
  "output differs" is expected for `pack-objects` (pack bytes depend on delta
  choices); elsewhere it points at a behaviour difference worth a look.
- Timing: `hyperfine -N` with warm cache, `--runs 10 --warmup 2` by default;
  scenarios whose validation run takes more than 60 s get 3 runs without
  warmup, more than 600 s a single run. Preparation steps run with
  hyperfine's `--prepare` and are not timed.
- `--check CMD` runs before and after every scenario; when it fails afterwards
  the scenario is repeated. Use it to make sure no other workload ran meanwhile.

## Build variants (target-cpu, PGO)

The default release profile (`Cargo.toml`) is fat LTO with one codegen unit
and `panic = "unwind"` (#592): ferabido relies on unwinding, for example lock
files are removed by `Drop` when a command panics, and the main thread turns
a panic of the command thread into exit code 101 after waiting for the pager.
Two further build-level options were measured against that baseline (#593,
#594); neither is the default and CI does not use them.

- `RUSTFLAGS=-Ctarget-cpu=x86-64-v3 cargo build --release -p ferabido`
  (AVX2): within noise for most scenarios, 1-3 % faster on some read paths,
  but about 3 % slower on `index-pack` and slower on `repack -a -d` of git.git.
  Not worth a separate distribution build.
- PGO, `scripts/pgo-build.sh --repos DIR`: builds an instrumented binary,
  runs every scenario of `scenarios.sh` once on gitea and git (about two
  minutes), merges the profiles with the `llvm-profdata` of rustc's LLVM
  (`rustup component add llvm-tools`) and rebuilds with `-Cprofile-use`
  (`--target-cpu CPU` adds a target CPU to both builds; `--help` lists the
  options). Measured on the desk PC (2026-12-07, interleaved runs, medians,
  identical output): 5-9 % faster for `status`, `log`, `rev-list --objects`,
  `cat-file --batch-check` and `grep`, 2-5 % for blame, diff, checkout,
  pack-objects and gitea's repack; `index-pack` about 2 % faster, `repack -a -d`
  of git.git about 7 % slower. Peak RSS slightly lower (smaller binary).
