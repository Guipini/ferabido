# ferabido-only modes

ferabido behaves exactly like git by default: same output, same exit codes, same
files on disk. Two settings that git does not have switch ferabido into modes of
its own. Both are off by default and only change what their documentation
says.

| Setting | Values | Environment | Documentation |
|---|---|---|---|
| `ferabido.correctness` | `git` (default), `strict` | `FERABIDO_CORRECTNESS` | [correctness.md](correctness.md) |
| `ferabido.performance` | `default` (default), `fast`, `max` | `FERABIDO_PERFORMANCE` | [performance.md](performance.md) |
| `ferabido.performance.<knob>` | per knob | none | [performance.md](performance.md) |

Issues: [#704](https://github.com/ferabido/ferabido/issues/704) (correctness),
[#590](https://github.com/ferabido/ferabido/issues/590) (performance).

## Configuration

```
ferabido.correctness::
	`git` (the default) reproduces git, including the behaviour git's own
	test suite marks as a known breakage (`test_expect_failure`). `strict`
	behaves as those tests say git should, for the cases listed in
	docs/modes/correctness.md. The value is not case sensitive.

ferabido.performance::
	The performance profile: `default` (git's limits and checks), `fast`
	(more threads and memory, commits read only as far as a command
	needs them; same result for an intact repository, same durability)
	or `max` (`fast` plus no flushes to disk: unsafe). It sets the
	defaults of the `ferabido.performance.<knob>` settings. Not case
	sensitive.

ferabido.performance.<knob>::
	One knob of the profile, overriding the profile's value; see
	docs/modes/performance.md for the list.
```

Precedence, highest first:

1. a library caller's choice (`ferabido::OpenOptions::correctness`,
   `ferabido::OpenOptions::performance`);
2. the environment variables `FERABIDO_CORRECTNESS` and `FERABIDO_PERFORMANCE`
   (meant for benchmarks and test runs; an empty value counts as unset);
3. the configuration (`-c`, worktree, local, global, system, as for every
   git setting);
4. the defaults `git` and `default`.

The knobs `ferabido.performance.<knob>` are read from the configuration only and
apply on top of whichever profile was chosen. A git setting that controls the
same thing (`core.deltaBaseCacheLimit`, `grep.threads`, `pack.threads`,
`index-pack --threads`, `checkout.workers`) always wins over the knob.

An invalid value is not fatal, unlike git's own settings: ferabido prints
`warning: ignoring invalid value '<v>' of <name> (expected one of: ...)`
(for knobs git's text for a bad boolean or number) and uses the default, so
a repository with a typo can still be repaired with `ferabido config`.

The modes are resolved once: by the command line once per process (from the
first configuration a command reads), by the library once per opened
repository (`ferabido::Repository::modes`). Commands that answer before they look
for a repository (`-h`, `--help-all`) see the configuration outside a
repository (system, global, `-c`) and the environment.

`git` itself ignores all `ferabido.*` settings, so a repository configured for
ferabido stays usable with git.
