#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
#
# Merges result files of bench/run.sh (one per repository and scenario group,
# as the run-benchmark workflow makes them) into one result.
#
#   bench/merge.sh --out FILE RESULT.json...
#
# The scenarios are concatenated; label, commit, tools and settings come from
# the first file; `machine` is the first machine, `machines` lists all of them
# (each job runs on its own runner: git and ferabido always share one); the
# time span covers all files. The Markdown table is written next to FILE.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
out=''
[[ ${1:-} == --out ]] && { out=$2; shift 2; }
[[ -n $out && $# -gt 0 ]] || { echo "usage: merge.sh --out FILE RESULT.json..." >&2; exit 2; }
jq -s '
  .[0] + {
    started: (map(.started) | min),
    finished: (map(.finished) | max),
    machines: (map(.machine) | unique),
    scenarios: (map(.scenarios) | add)
  }' "$@" >"$out"
bash "$here/render.sh" "$out" >"${out%.json}.md"
echo "merge.sh: $(jq '.scenarios | length' "$out") scenarios from $# files -> $out"
