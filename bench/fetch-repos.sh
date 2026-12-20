#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
#
# Fetches the pinned benchmark repositories of bench/repos.tsv.
#
#   bench/fetch-repos.sh --git PATH --dir DIR NAME...
#
# DIR/<name>.git becomes a bare repository with the history up to the pin as
# branch `main` (HEAD) and the tags of its line; nothing newer, so the numbers
# do not drift when the upstream moves on. An existing DIR/<name>.git that
# already has `main` at the pin is kept.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
git='' dir=''
while (($#)); do
    case $1 in
    --git) git=$2; shift 2 ;;
    --dir) dir=$2; shift 2 ;;
    *) break ;;
    esac
done
[[ -n $git && -n $dir && $# -gt 0 ]] || { echo "usage: fetch-repos.sh --git PATH --dir DIR NAME..." >&2; exit 2; }
mkdir -p "$dir"
for name in "$@"; do
    line=$(awk -F'\t' -v n="$name" '$1 == n' "$here/repos.tsv")
    [[ -n $line ]] || { echo "fetch-repos.sh: $name is not in repos.tsv" >&2; exit 1; }
    IFS=$'\t' read -r _ url pin tags <<<"$line"
    bare=$dir/$name.git
    refspecs=()
    if [[ $pin =~ ^[0-9a-f]{40}$ ]]; then
        refspecs+=("$pin:refs/heads/main")
    else
        # A tag: its commit becomes main.
        refspecs+=("+refs/tags/$pin:refs/tags/$pin")
    fi
    if [[ $tags != - ]]; then
        for t in $tags; do refspecs+=("+refs/tags/$t:refs/tags/$t"); done
    fi
    if [[ -d $bare ]] && "$git" -C "$bare" rev-parse -q --verify main >/dev/null &&
        [[ $("$git" -C "$bare" rev-parse main) == $("$git" -C "$bare" rev-parse -q --verify "$pin^{commit}" 2>/dev/null || echo none) ]]; then
        echo "fetch-repos.sh: $name: present"
        continue
    fi
    rm -rf "$bare"
    "$git" init -q --bare "$bare"
    echo "fetch-repos.sh: $name: fetching $url up to $pin"
    "$git" -C "$bare" fetch -q --no-tags "$url" "${refspecs[@]}"
    "$git" -C "$bare" update-ref refs/heads/main "$pin^{commit}"
    "$git" -C "$bare" symbolic-ref HEAD refs/heads/main
    "$git" -C "$bare" config gc.auto 0
    echo "fetch-repos.sh: $name: $("$git" -C "$bare" rev-list --count main) commits, $(du -sh "$bare" | cut -f1)"
done
