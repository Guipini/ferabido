// SPDX-License-Identifier: MIT
//! Messages of `ferabido setup`, ferabido's own command (no git reference).

use std::path::Path;

pub const USAGE: &str = "\
usage: ferabido setup --as-git [--ask] [--dir <directory>]
   or: ferabido setup --as-git --undo [--dir <directory>]
   or: ferabido setup --status [--dir <directory>]
   or: ferabido setup --credential-manager [--undo | --status] [--dir <directory>]

    --as-git    create git, git-upload-pack, git-receive-pack and
                git-upload-archive as links to ferabido
    --ask       show the git in use and ask first (default: yes)
    --undo      remove them again (only when they are ferabido)
    --status    show what `git` is now, change nothing
    --credential-manager
                install Git Credential Manager (sign-in to GitHub, GitLab,
                Bitbucket, Azure Repos) and make it the credential helper
                when none is set
    --dir <directory>
                where the links go (default: the directory of ferabido),
                or Git Credential Manager (default: the user's data directory)
";

pub const PATH_NONE: &str = "No `git` in PATH.";

pub const NOT_CHANGED: &str =
    "Nothing changed. To use ferabido as git later: ferabido setup --as-git";

/// How to go back, shown with the question, after the links are made and
/// by `--status` while they are there.
pub const UNDO_HINT: &str =
    "To go back to the previous git at any time: ferabido setup --as-git --undo";

pub const NO_TERMINAL: &str = "Not asking: no terminal.";

pub fn question(now: &str, dir: &Path) -> String {
    format!(
        "Ferabido can stand in for git: `git` (and the programs SSH remotes\n\
         start) as links to ferabido in {}.\n\
         {now}\n\
         You can undo it at any time with: ferabido setup --as-git --undo\n\
         Use ferabido as git? [Y/n] ",
        dir.display()
    )
}

pub fn option_needs_value(opt: &str) -> String {
    format!("option `{}' requires a value", opt.trim_start_matches('-'))
}

pub fn unknown_option(opt: &str) -> String {
    format!("unknown option `{}'", opt.trim_start_matches('-'))
}

pub fn no_own_path(why: &str) -> String {
    format!("cannot find the ferabido binary: {why}")
}

pub fn not_a_directory(dir: &Path) -> String {
    format!("'{}' is not a directory", dir.display())
}

pub fn would_replace(path: &Path) -> String {
    format!(
        "'{}' exists and is not ferabido; not replacing it (choose another --dir)",
        path.display()
    )
}

pub fn cannot_remove(path: &Path, why: &str) -> String {
    format!("cannot remove '{}': {why}", path.display())
}

pub fn cannot_create(path: &Path, why: &str) -> String {
    format!("cannot create '{}': {why}", path.display())
}

pub fn created(path: &Path) -> String {
    format!("created {}", path.display())
}

pub fn removed(path: &Path) -> String {
    format!("removed {}", path.display())
}

pub fn kept_other(path: &Path) -> String {
    format!(
        "warning: '{}' is not ferabido; left in place",
        path.display()
    )
}

pub fn status_none(dir: &Path) -> String {
    format!("No git in {}.", dir.display())
}

pub fn status_here(path: &Path, version: &str) -> String {
    format!("{} is ferabido ({version}).", path.display())
}

pub fn status_other_here(path: &Path, version: &str) -> String {
    format!("{} is not ferabido ({version}).", path.display())
}

pub fn path_first(path: &Path, version: &str) -> String {
    if version.is_empty() {
        format!("`git` in PATH: {}", path.display())
    } else {
        format!("`git` in PATH: {} ({version})", path.display())
    }
}

pub fn path_hint(dir: &Path) -> String {
    format!(
        "hint: another git comes first in PATH; put {} before it\n\
         hint: (and run `hash -r` in open shells)",
        dir.display()
    )
}
