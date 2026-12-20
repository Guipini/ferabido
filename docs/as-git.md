# Using Ferabido as git

Ferabido answers as git when it is started under the name `git`: a link
named `git` to the `ferabido` binary is all it takes. `ferabido setup`
creates and removes those links; it is Ferabido's own command and does not
exist under the name `git`.

```sh
ferabido setup --as-git          # make the links
ferabido setup --as-git --ask    # show the git in use, then ask (Enter = yes)
ferabido setup --status          # what `git` is now; changes nothing
ferabido setup --as-git --undo   # back to the previous git, at any time
```

`--dir <directory>` puts the links somewhere else than next to the binary.

## What it creates

`git`, plus the programs an SSH remote starts on a server:
`git-upload-pack`, `git-receive-pack` and `git-upload-archive`.

- Linux and macOS: symbolic links to `ferabido` (relative when they sit in
  the same directory).
- Windows: hard links to `ferabido.exe` (`git.exe`, ...), because symbolic
  links need extra rights there; a copy on another volume. A hard link
  keeps the old version after an update: run `ferabido setup --as-git`
  again, which replaces its own links.

Nothing that is not Ferabido is ever replaced or removed: an existing `git`
in the directory makes `--as-git` stop before it changes anything, and
`--undo` leaves it in place. The installed git elsewhere (`/usr/bin/git`,
Git for Windows) is not touched at all; it is only shadowed by coming later
in `PATH`.

## PATH

The links only win when their directory comes before the other git in
`PATH`. `setup` says which `git` your `PATH` finds first and gives a hint
when it is not Ferabido. Open shells may remember the old path: `hash -r`
(bash, zsh) or a new shell.

## Windows: credentials

With Git for Windows installed, signing in to GitHub and other hosts keeps
working through its Git Credential Manager: Ferabido reads the system
configuration of Git for Windows (`credential.helper = manager`) and finds
`git-credential-manager.exe` in its `mingw64\bin`, also when Ferabido is the
`git.exe` first in `PATH` and when Git for Windows is not in `PATH` at all
(the standard install locations are searched). A credential manager
installed on its own writes its absolute path into the configuration, which
Ferabido runs as it is. The test `credential_manager_of_git_for_windows_runs_through_the_link`
(`crates/ferabido-cli/tests/setup.rs`) checks this on the Windows runner.

Hooks and shell aliases need the `sh.exe` of Git for Windows on Windows,
with or without the links.

Programs that bring their own git (GitHub Desktop, Visual Studio) keep using
it whatever `PATH` says.
