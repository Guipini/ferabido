// SPDX-License-Identifier: MIT
//! `ferabido setup --credential-manager`: installs Git Credential Manager
//! (GCM) and makes it the credential helper.
//!
//! GCM is a separate program (MIT, git-ecosystem/git-credential-manager)
//! that signs in to GitHub, GitLab, Bitbucket and Azure Repos in the
//! browser and keeps the tokens in the system's credential store. Git for
//! Windows ships it; without Git for Windows ferabido has no helper and,
//! on Windows, no terminal prompt either, so HTTPS remotes that need a
//! sign-in fail. This command fills that gap on every platform.
//!
//! What it does:
//!
//! * downloads the release archive of the pinned version for this
//!   platform from GitHub, checks it against the SHA-256 compiled in here
//!   and unpacks it into `<dir>/<version>` (default: the platform's data
//!   directory, see [`default_dir`]);
//! * sets the global `credential.helper` to the path of
//!   `git-credential-manager`, but only when no `credential.helper` is set
//!   in the global or system configuration: an existing helper (Git for
//!   Windows' `manager`, `osxkeychain`, `store`, ...) is kept and named;
//! * on Linux sets the global `credential.credentialStore` (GCM needs one)
//!   when it is not set: `secretservice` with a desktop session, else
//!   `cache`;
//! * records what it set in `<dir>/ferabido-setup.txt`, so that `--undo`
//!   removes exactly that (and only while the values are unchanged), and
//!   then the directory.
//!
//! The configuration is written by running this binary as `config
//! --global`, so it lands where `git config --global` puts it.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use ferabido_hash::{HashKind, Hasher};

use crate::messages::credential_manager as msg;
use crate::prelude::*;

/// The pinned GCM version.
pub const VERSION: &str = "3.0.2";

/// The release archive per platform and its SHA-256 (taken from the
/// release, compared with the digests GitHub lists for it).
const ARCHIVES: &[(&str, &str, &str, &str)] = &[
    (
        "linux",
        "x86_64",
        "gcm-linux-x64-3.0.2.tar.gz",
        "b8e59e22a830006ca4d93e34513effbb2d9fc0c45d9ccf40395eaab7c4c1b97e",
    ),
    (
        "linux",
        "aarch64",
        "gcm-linux-arm64-3.0.2.tar.gz",
        "650360154f92bfdd4e836043453410385fb53c06630280aabcb8ece6143a1706",
    ),
    (
        "macos",
        "x86_64",
        "gcm-osx-x64-3.0.2.tar.gz",
        "a59672ed02fd5e785a4ff89a70890955a958015867995c1079023d3fbc6643b1",
    ),
    (
        "macos",
        "aarch64",
        "gcm-osx-arm64-3.0.2.tar.gz",
        "2031e8f81683ff0bd835a762e6cfd0831e9d28cdd5a55b10135c73e9498750cc",
    ),
    (
        "windows",
        "x86_64",
        "gcm-win-x64-3.0.2.zip",
        "9d2bef6e42a37654ea7ef33172bbcf1b6a1df6191fcf6a57dfbf39e1cbc27a0f",
    ),
    (
        "windows",
        "aarch64",
        "gcm-win-arm64-3.0.2.zip",
        "c3b815f2b964cea59e6a4c26962e7a5faf60d6053e0e72cf58fd79868ba41c63",
    ),
];

const RELEASES: &str = "https://github.com/git-ecosystem/git-credential-manager/releases/download";

/// The record of what was set, in the install directory.
const RECORD: &str = "ferabido-setup.txt";

/// What to do.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    Install,
    Undo,
    Status,
}

/// The archive name and SHA-256 for `os`/`arch`.
fn archive_for(os: &str, arch: &str) -> Option<(&'static str, &'static str)> {
    ARCHIVES
        .iter()
        .find(|(o, a, _, _)| *o == os && *a == arch)
        .map(|&(_, _, name, sum)| (name, sum))
}

/// The program's file name.
fn program_name() -> &'static str {
    if cfg!(windows) {
        "git-credential-manager.exe"
    } else {
        "git-credential-manager"
    }
}

/// Where GCM goes without `--dir`: `%LOCALAPPDATA%\Programs\Ferabido\
/// credential-manager` on Windows, `~/Library/Application Support/
/// Ferabido/credential-manager` on macOS, `$XDG_DATA_HOME/ferabido/
/// credential-manager` (`~/.local/share/...`) elsewhere.
pub fn default_dir() -> Option<PathBuf> {
    let var = |n: &str| {
        std::env::var_os(n)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        return var("LOCALAPPDATA").map(|d| {
            d.join("Programs")
                .join("Ferabido")
                .join("credential-manager")
        });
    }
    let home = var("HOME");
    if cfg!(target_os = "macos") {
        return home.map(|h| {
            h.join("Library")
                .join("Application Support")
                .join("Ferabido")
                .join("credential-manager")
        });
    }
    var("XDG_DATA_HOME")
        .or_else(|| home.map(|h| h.join(".local").join("share")))
        .map(|d| d.join("ferabido").join("credential-manager"))
}

/// `path` as a `credential.helper` value: forward slashes, and every
/// character the shell would read specially escaped with `\`, so that
/// both `sh -c` and ferabido's run without a shell take it as one word.
pub fn helper_value(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        if " \t'\"$`!*?[]()&;|<>#~={}".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Runs `ferabido setup --credential-manager ...`.
pub fn main(ctx: &Context, action: Action, dir: Option<PathBuf>) -> CmdResult {
    let exe = std::env::current_exe().map_err(|e| Die::Fatal(msg::no_own_path(&e.to_string())))?;
    let dir = match dir.or_else(default_dir) {
        Some(d) => d,
        None => return Err(Die::Fatal(msg::NO_DIR.to_string())),
    };
    let program = dir.join(VERSION).join(program_name());
    match action {
        Action::Install => install(ctx, &exe, &dir, &program)?,
        Action::Undo => undo(&exe, &dir, &program)?,
        Action::Status => {}
    }
    report(&exe, &program);
    Ok(0)
}

fn install(ctx: &Context, exe: &Path, dir: &Path, program: &Path) -> Result<(), Die> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let Some((name, sum)) = archive_for(os, arch) else {
        return Err(Die::Fatal(msg::no_build(os, arch)));
    };
    if version_of(program).is_some() {
        println!("{}", msg::already_installed(VERSION, program));
    } else {
        let url = format!("{RELEASES}/v{VERSION}/{name}");
        println!("{}", msg::downloading(&url));
        let data = download(ctx, &url)?;
        let got = sha256_hex(&data);
        if got != sum {
            return Err(Die::Fatal(msg::checksum_mismatch(name, sum, &got)));
        }
        let files = if name.ends_with(".zip") {
            unzip(&data)
        } else {
            untar_gz(&data)
        }
        .map_err(|e| Die::Fatal(msg::bad_archive(name, &e)))?;
        write_files(dir, &files).map_err(|e| Die::Fatal(msg::cannot_write(dir, &e)))?;
        if version_of(program).is_none() {
            return Err(Die::Fatal(msg::does_not_run(program)));
        }
        remove_other_versions(dir);
    }
    configure(exe, dir, program)
}

/// The settings to make, in order: `credential.helper`, and on Linux the
/// store. Existing settings are kept.
fn configure(exe: &Path, dir: &Path, program: &Path) -> Result<(), Die> {
    let ours = helper_value(program);
    let mut record = read_record(dir);
    let helpers: Vec<String> = ["--global", "--system"]
        .iter()
        .flat_map(|scope| config_get_all(exe, scope, "credential.helper"))
        .filter(|v| !v.is_empty())
        .collect();
    if helpers.is_empty() {
        config_set(exe, "credential.helper", &ours)?;
        record.retain(|(k, _)| k != "credential.helper");
        record.push(("credential.helper".into(), ours.clone()));
        println!("{}", msg::helper_set(&ours));
    } else if helpers.contains(&ours) {
        println!("{}", msg::helper_already(&ours));
    } else {
        println!("{}", msg::helper_kept(&helpers));
    }
    if cfg!(target_os = "linux") {
        let store_set = ["--global", "--system"]
            .iter()
            .any(|scope| !config_get_all(exe, scope, "credential.credentialStore").is_empty());
        if !store_set {
            let store = if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
                "secretservice"
            } else {
                "cache"
            };
            config_set(exe, "credential.credentialStore", store)?;
            record.retain(|(k, _)| k != "credential.credentialStore");
            record.push(("credential.credentialStore".into(), store.into()));
            println!("{}", msg::store_set(store));
        }
    }
    write_record(dir, &record).map_err(|e| Die::Fatal(msg::cannot_write(dir, &e.to_string())))?;
    println!("{}", msg::UNDO_HINT);
    Ok(())
}

fn undo(exe: &Path, dir: &Path, program: &Path) -> Result<(), Die> {
    for (key, value) in read_record(dir) {
        let now = config_get_all(exe, "--global", &key);
        if now.contains(&value) {
            let status = Command::new(exe)
                .args([
                    "config",
                    "--global",
                    "--fixed-value",
                    "--unset",
                    &key,
                    &value,
                ])
                .status();
            if status.map(|s| s.success()).unwrap_or(false) {
                println!("{}", msg::unset(&key));
            } else {
                eprintln!("warning: {}", msg::cannot_unset(&key));
            }
        } else {
            println!("{}", msg::changed_since(&key));
        }
    }
    let had = dir.join(VERSION).exists() || program.exists();
    if dir.exists() {
        std::fs::remove_dir_all(dir)
            .map_err(|e| Die::Fatal(msg::cannot_remove(dir, &e.to_string())))?;
    }
    if had {
        println!("{}", msg::removed(dir));
    }
    Ok(())
}

fn report(exe: &Path, program: &Path) {
    match version_of(program) {
        Some(v) => println!("{}", msg::status_installed(&v, program)),
        None => println!("{}", msg::STATUS_NOT_INSTALLED),
    }
    let helpers: Vec<String> = ["--global", "--system"]
        .iter()
        .flat_map(|scope| config_get_all(exe, scope, "credential.helper"))
        .filter(|v| !v.is_empty())
        .collect();
    println!("{}", msg::status_helpers(&helpers));
}

/// `<program> --version`, if it runs.
fn version_of(program: &Path) -> Option<String> {
    if !program.is_file() {
        return None;
    }
    let out = Command::new(program).arg("--version").output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The values of `key` in `scope` (`--global`, `--system`).
fn config_get_all(exe: &Path, scope: &str, key: &str) -> Vec<String> {
    let out = Command::new(exe)
        .args(["config", scope, "--get-all", key])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

fn config_set(exe: &Path, key: &str, value: &str) -> Result<(), Die> {
    let status = Command::new(exe)
        .args(["config", "--global", key, value])
        .status()
        .map_err(|e| Die::Fatal(msg::cannot_configure(key, &e.to_string())))?;
    if status.success() {
        Ok(())
    } else {
        Err(Die::Fatal(msg::cannot_configure(key, &status.to_string())))
    }
}

fn read_record(dir: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(dir.join(RECORD))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn write_record(dir: &Path, record: &[(String, String)]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut text =
        String::from("# Set by `ferabido setup --credential-manager`; `--undo` removes them.\n");
    for (k, v) in record {
        text.push_str(&format!("{k}={v}\n"));
    }
    std::fs::write(dir.join(RECORD), text)
}

fn download(ctx: &Context, url: &str) -> Result<Vec<u8>, Die> {
    let config = crate::repo::config_outside_repository(ctx);
    let env = ferabido_config::SystemEnv::default();
    let settings = ferabido_transport::Settings {
        resolver: None,
        env: &env,
        config: &config,
        ip: ferabido_transport::IpVersion::Any,
        base_env: ctx.child_env(),
        sink: crate::callbacks::stderr_sink(),
        credentials: ferabido_transport::credential::CredentialSource::Helpers,
    };
    ferabido_http::download(url, &settings)
        .map_err(|e| Die::Fatal(msg::download_failed(url, &e.to_string())))
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Hasher::new(HashKind::Sha256);
    h.update(data);
    match h.finalize() {
        Ok(id) => id.to_hex(),
        Err(_) => String::new(),
    }
}

/// A file of the archive: name (no directories), contents, executable.
type Entry = (String, Vec<u8>, bool);

/// A plain file name from the archive, or an error for anything else
/// (directories inside, absolute paths, `..`).
fn file_name(raw: &str) -> Result<Option<String>, String> {
    let name = raw.trim_start_matches("./");
    if name.is_empty() || name == "." {
        return Ok(None);
    }
    if name.contains('/') || name.contains('\\') || name == ".." || name.contains(':') {
        return Err(format!("unexpected entry '{raw}'"));
    }
    Ok(Some(name.to_string()))
}

/// The regular files of a gzip-compressed tar archive.
fn untar_gz(data: &[u8]) -> Result<Vec<Entry>, String> {
    let mut tar = Vec::new();
    flate2::read::GzDecoder::new(data)
        .read_to_end(&mut tar)
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + 512 <= tar.len() {
        let h = &tar[pos..pos + 512];
        if h.iter().all(|&b| b == 0) {
            break;
        }
        let field = |r: std::ops::Range<usize>| {
            let f = &h[r];
            let end = f.iter().position(|&b| b == 0).unwrap_or(f.len());
            String::from_utf8_lossy(&f[..end]).trim().to_string()
        };
        let size =
            usize::from_str_radix(&field(124..136), 8).map_err(|_| "bad size".to_string())?;
        let mode = u32::from_str_radix(&field(100..108), 8).unwrap_or(0o644);
        let mut name = field(0..100);
        if &h[257..262] == b"ustar" {
            let prefix = field(345..500);
            if !prefix.is_empty() {
                name = format!("{prefix}/{name}");
            }
        }
        let start = pos + 512;
        let end = start
            .checked_add(size)
            .filter(|&e| e <= tar.len())
            .ok_or("truncated")?;
        match h[156] {
            b'0' | 0 => {
                if let Some(n) = file_name(&name)? {
                    out.push((n, tar[start..end].to_vec(), mode & 0o111 != 0));
                }
            }
            b'5' => {
                file_name(&name)?;
            }
            other => {
                return Err(format!(
                    "unexpected entry type '{}' for '{name}'",
                    other as char
                ));
            }
        }
        pos = start + size.div_ceil(512) * 512;
    }
    Ok(out)
}

/// The files of a zip archive (stored or deflated).
fn unzip(data: &[u8]) -> Result<Vec<Entry>, String> {
    let u16_at = |p: usize| -> Result<usize, String> {
        data.get(p..p + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
            .ok_or_else(|| "truncated".to_string())
    };
    let u32_at = |p: usize| -> Result<usize, String> {
        data.get(p..p + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or_else(|| "truncated".to_string())
    };
    let eocd = (0..data.len().saturating_sub(21))
        .rev()
        .find(|&p| data[p..].starts_with(&[0x50, 0x4b, 0x05, 0x06]))
        .ok_or("no end of central directory")?;
    let count = u16_at(eocd + 10)?;
    let mut p = u32_at(eocd + 16)?;
    let mut out = Vec::new();
    for _ in 0..count {
        if u32_at(p)? != 0x0201_4b50 {
            return Err("bad central directory".into());
        }
        let method = u16_at(p + 10)?;
        let csize = u32_at(p + 20)?;
        let usize_ = u32_at(p + 24)?;
        let nlen = u16_at(p + 28)?;
        let elen = u16_at(p + 30)?;
        let clen = u16_at(p + 32)?;
        let local = u32_at(p + 42)?;
        let raw = data.get(p + 46..p + 46 + nlen).ok_or("truncated")?;
        let name = String::from_utf8_lossy(raw).to_string();
        p += 46 + nlen + elen + clen;
        if name.ends_with('/') {
            continue;
        }
        let Some(name) = file_name(&name)? else {
            continue;
        };
        if u32_at(local)? != 0x0403_4b50 {
            return Err("bad local header".into());
        }
        let start = local + 30 + u16_at(local + 26)? + u16_at(local + 28)?;
        let comp = data.get(start..start + csize).ok_or("truncated")?;
        let body = match method {
            0 => comp.to_vec(),
            8 => {
                let mut v = Vec::with_capacity(usize_);
                flate2::read::DeflateDecoder::new(comp)
                    .read_to_end(&mut v)
                    .map_err(|e| e.to_string())?;
                v
            }
            m => return Err(format!("compression method {m} of '{name}'")),
        };
        if body.len() != usize_ {
            return Err(format!("size of '{name}'"));
        }
        out.push((name, body, true));
    }
    Ok(out)
}

/// Write `files` to `<dir>/<VERSION>` through a temporary directory, so
/// that a half-written install is never in place.
fn write_files(dir: &Path, files: &[Entry]) -> Result<(), String> {
    let target = dir.join(VERSION);
    let tmp = dir.join(format!("{VERSION}.tmp"));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    for (name, body, exec) in files {
        let path = tmp.join(name);
        std::fs::write(&path, body).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = if *exec { 0o755 } else { 0o644 };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(unix))]
        let _ = exec;
    }
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&tmp, &target).map_err(|e| e.to_string())
}

/// Remove the directories of other GCM versions installed here before.
fn remove_other_versions(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name != VERSION
            && name.chars().next().is_some_and(|c| c.is_ascii_digit())
            && e.path().is_dir()
        {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_release_target_has_an_archive() {
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "x86_64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let (name, sum) = archive_for(os, arch).expect("archive");
            assert!(name.contains(VERSION), "{name}");
            assert_eq!(sum.len(), 64);
        }
        assert!(archive_for("freebsd", "x86_64").is_none());
    }

    #[test]
    fn helper_value_survives_the_shell() {
        let v = helper_value(Path::new(
            r"C:\Users\Jo Doe\AppData\gcm (x)\git-credential-manager.exe",
        ));
        assert_eq!(
            v,
            r"C:/Users/Jo\ Doe/AppData/gcm\ \(x\)/git-credential-manager.exe"
        );
        let words =
            ferabido_transport::command::split_words(format!("{v} get").as_bytes()).expect("words");
        assert_eq!(
            words[0],
            "C:/Users/Jo Doe/AppData/gcm (x)/git-credential-manager.exe"
        );
        assert_eq!(words[1], "get");
    }

    #[test]
    fn file_names_stay_in_the_directory() {
        assert_eq!(
            file_name("./git-credential-manager").unwrap().as_deref(),
            Some("git-credential-manager")
        );
        assert_eq!(file_name("./").unwrap(), None);
        for bad in ["../x", "/etc/passwd", "a/b", "C:x", ".."] {
            assert!(file_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn reads_tar_gz_and_zip() {
        use std::io::Write as _;
        // tar.gz with "./" and one executable file
        let mut tar = Vec::new();
        let mut header = |name: &str, mode: &str, size: usize, kind: u8| {
            let mut h = [0u8; 512];
            h[..name.len()].copy_from_slice(name.as_bytes());
            h[100..100 + mode.len()].copy_from_slice(mode.as_bytes());
            let s = format!("{size:011o}");
            h[124..135].copy_from_slice(s.as_bytes());
            h[156] = kind;
            h[257..262].copy_from_slice(b"ustar");
            tar.extend_from_slice(&h);
        };
        header("./", "0000755", 0, b'5');
        header("./prog", "0000755", 3, b'0');
        tar.extend_from_slice(b"abc");
        tar.resize(tar.len() + 509, 0);
        tar.resize(tar.len() + 1024, 0);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&tar).unwrap();
        let files = untar_gz(&gz.finish().unwrap()).unwrap();
        assert_eq!(files, vec![("prog".to_string(), b"abc".to_vec(), true)]);

        // zip with one deflated file
        let body = b"hello hello hello";
        let mut d = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        d.write_all(body).unwrap();
        let comp = d.finish().unwrap();
        let name = b"a.dll";
        let mut z = Vec::new();
        z.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        z.extend_from_slice(&[0; 22]);
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(name);
        z.extend_from_slice(&comp);
        let cd = z.len();
        z.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        z.extend_from_slice(&[0; 6]);
        z.extend_from_slice(&8u16.to_le_bytes());
        z.extend_from_slice(&[0; 8]);
        z.extend_from_slice(&(comp.len() as u32).to_le_bytes());
        z.extend_from_slice(&(body.len() as u32).to_le_bytes());
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&[0; 12]);
        z.extend_from_slice(&0u32.to_le_bytes());
        z.extend_from_slice(name);
        let cd_len = z.len() - cd;
        z.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0]);
        z.extend_from_slice(&(cd_len as u32).to_le_bytes());
        z.extend_from_slice(&(cd as u32).to_le_bytes());
        z.extend_from_slice(&[0, 0]);
        let files = unzip(&z).unwrap();
        assert_eq!(files, vec![("a.dll".to_string(), body.to_vec(), true)]);
    }
}
