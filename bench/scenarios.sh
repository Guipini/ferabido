# SPDX-License-Identifier: MIT
#
# Benchmark scenarios (issue #77), sourced by bench/run.sh once per repository.
#
# Each `sc` line is one scenario that runs identically for git and ferabido:
#
#   sc NAME [--prep "ACTION ARGS"] [--cleanup "ACTION ARGS"] [--input FILE] -- ARGS...
#
# ARGS are the arguments after the binary. ACTION is one of bench/lib/prep.sh's
# actions; it runs with the reference git before every timed run. Commands use
# `-C DIR`, never the current directory. Available paths:
#
#   $BARE   the bare source repository (--repos DIR/<repo>.git, never modified)
#   $WT     clean worktree clone (read-only scenarios)
#   $DIRTY  worktree clone with DIRTY_FILES modified and DIRTY_FILES untracked files
#   $MUT    worktree clone that scenarios reset before every run
#   $TMP    scratch directory for copies and clones
#   $BASE   the commit $WT, $DIRTY and $MUT start from
#   $PACK   the largest pack file of $BARE
#   $OBJS   `rev-list --objects --all` of $BARE (input for pack-objects)
#   $BEHIND a clone with branch `bench` at $PULL_OLD and only the objects
#           up to it; its origin ($REMOTE) has `bench` at $PULL_NEW

# Per-repository parameters (bench/repos.tsv pins every repository, so
# `main~N` names the same commit in every run): a large revision range A..B,
# a file with long history (blame, log -L, path-limited log), a directory
# with many changes (path-limited rev-list), a grep pattern, and one step
# for pull.
case $REPO in
git)
    A=v2.40.0 B=v2.50.0 FILE=Makefile LINES=1,40 DIR=builtin PATTERN=strbuf_addf
    PULL_OLD=v2.49.0 PULL_NEW=v2.50.0
    ;;
linux)
    A=v6.1 B=v6.6 FILE=Makefile LINES=1,40 DIR=fs/ext4 PATTERN=EXPORT_SYMBOL_GPL
    PULL_OLD=v6.5 PULL_NEW=v6.6
    ;;
nixpkgs)
    A=main~5000 B=main FILE=lib/strings.nix LINES=1,40 DIR=pkgs/development/python-modules
    PATTERN=fetchFromGitHub PULL_OLD=main~200 PULL_NEW=main
    ;;
homebrew-core)
    A=main~20000 B=main FILE=tap_migrations.json LINES=1,40 DIR=Formula/g PATTERN=depends_on
    PULL_OLD=main~200 PULL_NEW=main
    ;;
winget-pkgs)
    A=main~20000 B=main FILE=Tools/YamlCreate.ps1 LINES=1,40 DIR=manifests/m/Microsoft
    PATTERN=PackageIdentifier PULL_OLD=main~200 PULL_NEW=main
    ;;
*)
    echo "scenarios.sh: no parameters for repository '$REPO'" >&2
    return 1
    ;;
esac

# Read-only, worktree.
sc status-clean -- -C "$WT" status
sc status-dirty -- -C "$DIRTY" status
sc log-oneline -- -C "$WT" log --oneline
sc log-p-200 -- -C "$WT" log -p -n 200
sc log-L -- -C "$WT" log "-L$LINES:$FILE"
sc rev-list-objects -- -C "$WT" rev-list --all --objects
sc fsck-connectivity -- -C "$WT" fsck --connectivity-only
sc cat-file-batch-check -- -C "$WT" cat-file --batch-all-objects --batch-check
sc diff-stat -- -C "$WT" diff --stat "$A" "$B"
sc blame -- -C "$WT" blame -- "$FILE"
sc log-path -- -C "$WT" log --oneline -- "$FILE"
sc rev-list-count-dir -- -C "$WT" rev-list --count HEAD -- "$DIR"
sc grep -- -C "$WT" grep -e "$PATTERN"
sc fetch-noop -- -C "$WT" fetch -q origin

# Packs.
sc index-pack --prep "rmrf $TMP/ip.idx $TMP/ip.rev" --cleanup "rmrf $TMP/ip.idx $TMP/ip.rev" \
    -- -C "$WT" index-pack -o "$TMP/ip.idx" "$PACK"
sc pack-objects --input "$OBJS" -- -C "$WT" pack-objects -q --stdout
sc repack-ad --prep "copy $BARE $TMP/repack" --cleanup "rmrf $TMP/repack" \
    -- -C "$TMP/repack" repack -a -d -q

# Clone and checkout.
sc clone-local --prep "rmrf $TMP/clone" --cleanup "rmrf $TMP/clone" \
    -- clone -q "$BARE" "$TMP/clone"
sc checkout-full --prep "noco $BARE $TMP/noco" --cleanup "rmrf $TMP/noco" \
    -- -C "$TMP/noco" checkout -q -f "$B"
sc checkout-switch --prep "reset $MUT $A" -- -C "$MUT" checkout -q "$B"
# One release behind: fetch the new objects from a local remote, fast-forward
# and update the worktree. Every run starts from a hard-linked copy of $BEHIND.
sc pull-ff --prep "copy $BEHIND $TMP/pull" --cleanup "rmrf $TMP/pull" \
    -- -C "$TMP/pull" pull -q --ff-only

# Writing.
sc add-A --prep "dirty $MUT $BASE $DIRTY_FILES" -- -C "$MUT" add -A
sc commit --prep "staged $MUT $BASE $DIRTY_FILES" -- -C "$MUT" commit -q -m bench
sc gc --prep "copy $BARE $TMP/gc" --cleanup "rmrf $TMP/gc" -- -C "$TMP/gc" gc -q
