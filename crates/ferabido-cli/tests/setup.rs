// SPDX-License-Identifier: MIT
//! `ferabido setup --as-git`: ferabido's own command, which puts `git` and
//! the dashed server programs next to the binary as ferabido, refuses to
//! replace a git that is not ferabido, and takes them out again.
//!
//! On Windows the test also starts the credential manager of Git for
//! Windows through the new `git.exe`, as `credential.helper = manager`
//! does: what makes pushing to GitHub work there.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FERABIDO: &str = env!("CARGO_BIN_EXE_ferabido");
const EXE: &str = std::env::consts::EXE_SUFFIX;
const NAMES: [&str; 4] = [
    "git",
    "git-upload-pack",
    "git-receive-pack",
    "git-upload-archive",
];

/// A directory with a copy of the ferabido binary in it.
struct Install {
    _tmp: tempfile::TempDir,
    bin: PathBuf,
}

impl Install {
    fn new() -> Install {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        std::fs::copy(FERABIDO, bin.join(format!("ferabido{EXE}"))).unwrap();
        Install { _tmp: tmp, bin }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.bin.join(format!("{name}{EXE}"))
    }

    /// Runs the copied ferabido with `bin` first in `PATH`.
    fn ferabido(&self, args: &[&str]) -> Output {
        self.run(&self.file("ferabido"), args)
    }

    fn run(&self, program: &Path, args: &[&str]) -> Output {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut dirs = vec![self.bin.clone()];
        dirs.extend(std::env::split_paths(&path));
        let path = std::env::join_paths(dirs).unwrap();
        // A binary copied a moment ago can still be open for writing in a
        // child another test thread forked meanwhile (ETXTBSY): try again.
        for _ in 0..50 {
            match Command::new(program)
                .args(args)
                .env("PATH", &path)
                .env_remove("GIT_DIR")
                .output()
            {
                Ok(o) => return o,
                Err(e) if e.raw_os_error() == Some(26) && cfg!(unix) => {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                Err(e) => panic!("{}: {e}", program.display()),
            }
        }
        panic!("{}: text file busy", program.display())
    }
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn as_git_creates_working_links_and_undo_removes_them() {
    let inst = Install::new();
    let out = inst.ferabido(&["setup", "--as-git"]);
    assert!(out.status.success(), "{out:?}");
    for name in NAMES {
        assert!(
            inst.file(name).is_file(),
            "{name} missing: {}",
            stdout(&out)
        );
    }
    let version = inst.run(&inst.file("git"), &["--version"]);
    assert!(stdout(&version).contains(".ferabido."), "{version:?}");
    // The link is `git` now: the dashed form runs the built-in.
    let ls = inst.run(&inst.file("git-upload-pack"), &["-h"]);
    assert!(
        String::from_utf8_lossy(&ls.stderr).contains("git-upload-pack")
            || stdout(&ls).contains("git-upload-pack"),
        "{ls:?}"
    );
    let status = inst.ferabido(&["setup", "--status"]);
    assert!(stdout(&status).contains("is ferabido"), "{status:?}");
    assert!(
        stdout(&status).contains("ferabido setup --as-git --undo"),
        "{status:?}"
    );

    // Again: replaces its own links without complaint.
    let again = inst.ferabido(&["setup", "--as-git"]);
    assert!(again.status.success(), "{again:?}");

    let undo = inst.ferabido(&["setup", "--as-git", "--undo"]);
    assert!(undo.status.success(), "{undo:?}");
    for name in NAMES {
        assert!(!inst.file(name).exists(), "{name} still there");
    }
    assert!(inst.file("ferabido").is_file());
}

#[test]
fn a_git_that_is_not_ferabido_stays() {
    let inst = Install::new();
    let other = inst.bin.join(format!("git{EXE}"));
    std::fs::write(&other, b"not ferabido").unwrap();
    let out = inst.ferabido(&["setup", "--as-git"]);
    assert_eq!(out.status.code(), Some(128), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("is not ferabido"));
    assert_eq!(std::fs::read(&other).unwrap(), b"not ferabido");
    assert!(!inst.file("git-upload-pack").exists());

    let undo = inst.ferabido(&["setup", "--as-git", "--undo"]);
    assert!(undo.status.success(), "{undo:?}");
    assert_eq!(std::fs::read(&other).unwrap(), b"not ferabido");
}

#[test]
fn setup_is_not_a_git_command() {
    let inst = Install::new();
    let made = inst.ferabido(&["setup", "--as-git"]);
    assert!(made.status.success(), "{made:?}");
    let out = inst.run(&inst.file("git"), &["setup", "--status"]);
    assert!(!out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("'setup' is not a git command"));
}

#[test]
fn usage_without_an_action() {
    let inst = Install::new();
    let out = inst.ferabido(&["setup"]);
    assert_eq!(out.status.code(), Some(129));
    assert!(stdout(&out).starts_with("usage: ferabido setup --as-git"));
    let help = inst.ferabido(&["setup", "-h"]);
    assert_eq!(help.status.code(), Some(0));
}

/// The credential manager of Git for Windows, started by ferabido as
/// `git.exe`: `git credential-manager --version` finds
/// `git-credential-manager.exe` in the MinGW directory of the installation.
#[cfg(windows)]
#[test]
fn credential_manager_of_git_for_windows_runs_through_the_link() {
    let has_gcm = ["ProgramFiles", "ProgramW6432"].iter().any(|v| {
        std::env::var_os(v).is_some_and(|b| {
            Path::new(&b)
                .join("Git/mingw64/bin/git-credential-manager.exe")
                .is_file()
        })
    });
    if !has_gcm {
        eprintln!("no Git Credential Manager of Git for Windows here; skipped");
        return;
    }
    let inst = Install::new();
    let made = inst.ferabido(&["setup", "--as-git"]);
    assert!(made.status.success(), "{made:?}");
    let out = inst.run(&inst.file("git"), &["credential-manager", "--version"]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        stdout(&out)
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit()),
        "{out:?}"
    );
}
