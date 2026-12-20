// SPDX-License-Identifier: MIT
//! `ferabido setup`: puts ferabido in place of git, and takes it out again.
//!
//! This is ferabido's own command; git has nothing like it. It runs only
//! under the names `ferabido` and `fer`: run as `git`, `setup` is an
//! unknown command, as in git.
//!
//! `--as-git` creates `git` and the dashed server programs an SSH remote
//! starts (`git-upload-pack`, `git-receive-pack`, `git-upload-archive`)
//! in the directory of the ferabido binary, or in `--dir`:
//!
//! * on Unix symbolic links to the binary (relative when it sits in the
//!   same directory, so that the directory can move);
//! * on Windows, where symbolic links need extra rights, hard links to
//!   `ferabido.exe` (a copy on another volume). They do not follow an
//!   update of ferabido; running `setup --as-git` again refreshes them.
//!
//! An existing file of that name is replaced only when it is ferabido
//! itself (its `--version` names ferabido), so an installed git is never
//! overwritten. `--undo` removes the same names, again only ferabido ones.
//! Afterwards the command says which `git` `PATH` finds first: when that is
//! not the new one, the directory has to come earlier in `PATH`.
//!
//! `--status` reports the same without changing anything.
//!
//! `--as-git --ask` (the install scripts run it) first shows which git
//! `PATH` finds now and asks; the default is yes. Without a terminal on
//! stdin it changes nothing and says how to do it later.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::messages::setup as msg;
use crate::prelude::*;

/// The names created, without the `.exe` of Windows: `git` and the
/// programs `ssh` starts on a server.
pub const NAMES: &[&str] = &[
    "git",
    "git-upload-pack",
    "git-receive-pack",
    "git-upload-archive",
];

/// What `setup` was asked to do.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    Install,
    Undo,
    Status,
    /// `--credential-manager` with its action ([`crate::credential_manager`]).
    CredentialManager(crate::credential_manager::Action),
}

/// The parsed command line.
#[derive(Debug, PartialEq, Eq)]
struct Options {
    action: Action,
    dir: Option<PathBuf>,
    ask: bool,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let (mut as_git, mut undo, mut status, mut ask) = (false, false, false, false);
    let mut gcm = false;
    let mut dir = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--as-git" => as_git = true,
            "--credential-manager" => gcm = true,
            "--undo" => undo = true,
            "--status" => status = true,
            "--ask" => ask = true,
            "--dir" => match it.next() {
                Some(d) => dir = Some(PathBuf::from(d)),
                None => return Err(msg::option_needs_value("--dir")),
            },
            "-h" | "--help" => return Err(String::new()),
            other => match other.strip_prefix("--dir=") {
                Some(d) => dir = Some(PathBuf::from(d)),
                None => return Err(msg::unknown_option(other)),
            },
        }
    }
    if gcm {
        use crate::credential_manager::Action as G;
        let action = match (as_git, ask, undo, status) {
            (false, false, false, false) => G::Install,
            (false, false, true, false) => G::Undo,
            (false, false, false, true) => G::Status,
            _ => return Err(String::new()),
        };
        return Ok(Options {
            action: Action::CredentialManager(action),
            dir,
            ask,
        });
    }
    let action = match (as_git, undo, status) {
        (true, false, false) => Action::Install,
        _ if ask => return Err(String::new()),
        (true, true, false) => Action::Undo,
        (false, false, true) => Action::Status,
        _ => return Err(String::new()),
    };
    Ok(Options { action, dir, ask })
}

/// Runs `ferabido setup <args>`; `args` starts after `setup`.
pub fn main(ctx: &Context, args: &[String]) -> CmdResult {
    let opts = match parse(args) {
        Ok(o) => o,
        Err(e) if e.is_empty() => {
            print!("{}", msg::USAGE);
            return Ok(if args.iter().any(|a| a == "-h" || a == "--help") {
                0
            } else {
                129
            });
        }
        Err(e) => {
            eprintln!("error: {e}");
            eprint!("{}", msg::USAGE);
            return Ok(129);
        }
    };
    if let Action::CredentialManager(action) = opts.action {
        return crate::credential_manager::main(ctx, action, opts.dir);
    }
    let exe = std::env::current_exe().map_err(|e| Die::Fatal(msg::no_own_path(&e.to_string())))?;
    let dir = match &opts.dir {
        Some(d) => d.clone(),
        None => exe
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| Die::Fatal(msg::no_own_path("no parent directory")))?,
    };
    match opts.action {
        Action::Install if opts.ask && !confirm(&dir) => {
            println!("{}", msg::NOT_CHANGED);
            return Ok(0);
        }
        Action::Install => install(&exe, &dir)?,
        Action::Undo => undo(&dir)?,
        Action::Status | Action::CredentialManager(_) => {}
    }
    report(&dir);
    Ok(0)
}

/// The file name of `name` on this platform.
fn file_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// What a file of one of the [`NAMES`] is.
#[derive(Debug, PartialEq, Eq)]
enum Found {
    Missing,
    /// Ferabido, with the first line of its `--version`.
    Ferabido(String),
    /// Anything else: a git, or a program that does not answer.
    Other(String),
}

/// Runs `path --version` and sorts the answer. The dashed programs answer
/// as `git` would not (`git-upload-pack --version` is an error), so they
/// are judged by the `git` next to them: see [`classify_dir`].
fn classify(path: &Path) -> Found {
    if std::fs::symlink_metadata(path).is_err() {
        return Found::Missing;
    }
    let out = Command::new(path)
        .arg("--version")
        .env_remove("GIT_DIR")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let first = match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .to_string(),
        Err(e) => return Found::Other(e.to_string()),
    };
    if first.contains(".ferabido.") {
        Found::Ferabido(first)
    } else {
        Found::Other(first)
    }
}

/// Whether the file at `path` is ferabido: a link to it (Unix), or the
/// same bytes as `exe` or a binary that says it is ferabido.
fn is_ferabido(path: &Path, exe: Option<&Path>) -> bool {
    if let (Ok(a), Some(b)) = (path.canonicalize(), exe.and_then(|e| e.canonicalize().ok()))
        && a == b
    {
        return true;
    }
    if let Some(name) = path.file_name().and_then(|n| n.to_str())
        && name.trim_end_matches(".exe") != "git"
    {
        // `git-upload-pack --version` does not print a version. Ferabido
        // when it has the bytes of this binary, or of the `git` next to it
        // when that is ferabido (Windows copies from an older version), or
        // when it links to a ferabido elsewhere.
        let git = path.with_file_name(file_name("git"));
        return exe.is_some_and(|e| same_content(path, e))
            || (same_content(path, &git) && matches!(classify(&git), Found::Ferabido(_)))
            || is_ferabido_binary(path);
    }
    matches!(classify(path), Found::Ferabido(_))
}

/// Whether two files have the same bytes.
fn same_content(a: &Path, b: &Path) -> bool {
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(x), Ok(y)) if x.len() == y.len() => {}
        _ => return false,
    }
    matches!((std::fs::read(a), std::fs::read(b)), (Ok(x), Ok(y)) if x == y)
}

/// Whether the binary at `path` names ferabido in its version string,
/// without running it under a dashed name.
fn is_ferabido_binary(path: &Path) -> bool {
    let target = std::fs::read_link(path)
        .map(|t| path.parent().map(|p| p.join(&t)).unwrap_or(t))
        .unwrap_or_else(|_| path.to_path_buf());
    let probe = Command::new(&target)
        .arg0_ferabido()
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    probe.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(".ferabido."))
}

/// Starting a program under the name `ferabido`, where the platform lets
/// the caller choose `argv[0]`.
trait Arg0 {
    fn arg0_ferabido(&mut self) -> &mut Self;
}

impl Arg0 for Command {
    #[cfg(unix)]
    fn arg0_ferabido(&mut self) -> &mut Self {
        std::os::unix::process::CommandExt::arg0(self, "ferabido")
    }
    #[cfg(not(unix))]
    fn arg0_ferabido(&mut self) -> &mut Self {
        self
    }
}

fn install(exe: &Path, dir: &Path) -> Result<(), Die> {
    if !dir.is_dir() {
        return Err(Die::Fatal(msg::not_a_directory(dir)));
    }
    // Refuse before changing anything: a git that is not ferabido stays.
    for name in NAMES {
        let path = dir.join(file_name(name));
        if std::fs::symlink_metadata(&path).is_ok() && !is_ferabido(&path, Some(exe)) {
            return Err(Die::Fatal(msg::would_replace(&path)));
        }
    }
    for name in NAMES {
        let path = dir.join(file_name(name));
        if path.as_path() == exe {
            continue;
        }
        if std::fs::symlink_metadata(&path).is_ok() {
            std::fs::remove_file(&path)
                .map_err(|e| Die::Fatal(msg::cannot_remove(&path, &e.to_string())))?;
        }
        link(exe, &path).map_err(|e| Die::Fatal(msg::cannot_create(&path, &e.to_string())))?;
        println!("{}", msg::created(&path));
    }
    Ok(())
}

#[cfg(unix)]
fn link(exe: &Path, path: &Path) -> std::io::Result<()> {
    // Relative when the link sits next to the binary.
    let target: PathBuf = match (exe.parent(), path.parent(), exe.file_name()) {
        (Some(a), Some(b), Some(n)) if same_dir(a, b) => PathBuf::from(n),
        _ => exe.to_path_buf(),
    };
    std::os::unix::fs::symlink(target, path)
}

#[cfg(not(unix))]
fn link(exe: &Path, path: &Path) -> std::io::Result<()> {
    std::fs::hard_link(exe, path).or_else(|_| std::fs::copy(exe, path).map(|_| ()))
}

#[cfg(unix)]
fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

fn undo(dir: &Path) -> Result<(), Die> {
    let exe = std::env::current_exe().ok();
    for name in NAMES {
        let path = dir.join(file_name(name));
        if std::fs::symlink_metadata(&path).is_err() {
            continue;
        }
        if exe.as_deref() == Some(path.as_path()) {
            continue;
        }
        if !is_ferabido(&path, exe.as_deref()) {
            eprintln!("{}", msg::kept_other(&path));
            continue;
        }
        std::fs::remove_file(&path)
            .map_err(|e| Die::Fatal(msg::cannot_remove(&path, &e.to_string())))?;
        println!("{}", msg::removed(&path));
    }
    Ok(())
}

/// Asks whether to go on, yes by default; `false` without a terminal
/// (nothing changes unseen) or on an answer other than yes.
fn confirm(dir: &Path) -> bool {
    use std::io::{BufRead, IsTerminal, Write};
    let stdin = std::io::stdin();
    if !stdin.is_terminal() {
        println!("{}", msg::NO_TERMINAL);
        return false;
    }
    let now = git_in_path()
        .map(|p| {
            let v = match classify(&p) {
                Found::Ferabido(v) | Found::Other(v) => v,
                Found::Missing => String::new(),
            };
            msg::path_first(&p, &v)
        })
        .unwrap_or_else(|| msg::PATH_NONE.to_string());
    print!("{}", msg::question(&now, dir));
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if stdin.lock().read_line(&mut line).is_err() {
        return false;
    }
    // Enter alone is yes.
    matches!(
        line.trim().to_ascii_lowercase().as_str(),
        "" | "y" | "yes" | "j" | "ja"
    )
}

/// The first `git` in `PATH`, as a shell would start it.
fn git_in_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let name = file_name("git");
    std::env::split_paths(&path)
        .filter(|d| !d.as_os_str().is_empty())
        .map(|d| d.join(&name))
        .find(|p| p.is_file())
}

/// Prints where `git` resolves now and what it is.
fn report(dir: &Path) {
    let here = dir.join(file_name("git"));
    match classify(&here) {
        Found::Missing => println!("{}", msg::status_none(dir)),
        Found::Ferabido(v) => {
            println!("{}", msg::status_here(&here, &v));
            println!("{}", msg::UNDO_HINT);
        }
        Found::Other(v) => println!("{}", msg::status_other_here(&here, &v)),
    }
    match git_in_path() {
        None => println!("{}", msg::PATH_NONE),
        Some(p) => {
            let first = match classify(&p) {
                Found::Ferabido(v) | Found::Other(v) => v,
                Found::Missing => String::new(),
            };
            println!("{}", msg::path_first(&p, &first));
            let ours =
                matches!((p.parent(), here.parent()), (Some(a), Some(b)) if same_place(a, b));
            if here.exists() && !ours {
                println!("{}", msg::path_hint(dir));
            }
        }
    }
}

fn same_place(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn parses_the_three_forms() {
        assert_eq!(
            parse(&s(&["--as-git"])),
            Ok(Options {
                action: Action::Install,
                dir: None,
                ask: false
            })
        );
        assert_eq!(
            parse(&s(&["--as-git", "--undo", "--dir", "/x"])),
            Ok(Options {
                action: Action::Undo,
                dir: Some(PathBuf::from("/x")),
                ask: false
            })
        );
        assert_eq!(
            parse(&s(&["--status", "--dir=/y"])),
            Ok(Options {
                action: Action::Status,
                dir: Some(PathBuf::from("/y")),
                ask: false
            })
        );
        assert_eq!(
            parse(&s(&["--as-git", "--ask"])),
            Ok(Options {
                action: Action::Install,
                dir: None,
                ask: true
            })
        );
    }

    #[test]
    fn rejects_mixed_and_unknown() {
        assert_eq!(parse(&s(&[])), Err(String::new()));
        assert_eq!(parse(&s(&["--undo"])), Err(String::new()));
        assert_eq!(parse(&s(&["--as-git", "--status"])), Err(String::new()));
        assert_eq!(parse(&s(&["--status", "--ask"])), Err(String::new()));
        assert_eq!(
            parse(&s(&["--as-git", "--undo", "--ask"])),
            Err(String::new())
        );
        assert!(parse(&s(&["--frob"])).unwrap_err().contains("`frob'"));
        assert!(parse(&s(&["--dir"])).unwrap_err().contains("`dir'"));
    }
}
