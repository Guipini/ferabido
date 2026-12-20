// SPDX-License-Identifier: MIT
//! Messages of `ferabido setup --credential-manager` (ferabido's own
//! command, no git reference).

use std::path::Path;

pub const NO_DIR: &str =
    "cannot tell where to install Git Credential Manager; give a directory with --dir";

pub const UNDO_HINT: &str =
    "To remove it again at any time: ferabido setup --credential-manager --undo";

pub const STATUS_NOT_INSTALLED: &str = "Git Credential Manager is not installed by ferabido.";

pub fn no_own_path(why: &str) -> String {
    format!("cannot find the ferabido binary: {why}")
}

pub fn no_build(os: &str, arch: &str) -> String {
    format!("Git Credential Manager has no build for {os} on {arch}")
}

pub fn already_installed(version: &str, program: &Path) -> String {
    format!(
        "Git Credential Manager {version} is already installed: {}",
        program.display()
    )
}

pub fn downloading(url: &str) -> String {
    format!("Downloading {url}")
}

pub fn download_failed(url: &str, why: &str) -> String {
    format!("cannot download {url}: {why}")
}

pub fn checksum_mismatch(name: &str, want: &str, got: &str) -> String {
    format!("{name} has the wrong SHA-256 (expected {want}, got {got}); nothing was installed")
}

pub fn bad_archive(name: &str, why: &str) -> String {
    format!("cannot unpack {name}: {why}")
}

pub fn cannot_write(dir: &Path, why: &str) -> String {
    format!("cannot write to {}: {why}", dir.display())
}

pub fn cannot_remove(dir: &Path, why: &str) -> String {
    format!("cannot remove {}: {why}", dir.display())
}

pub fn does_not_run(program: &Path) -> String {
    format!("{} was installed but does not run", program.display())
}

pub fn cannot_configure(key: &str, why: &str) -> String {
    format!("cannot set {key}: {why}")
}

pub fn helper_set(value: &str) -> String {
    format!("Set credential.helper (global) to {value}")
}

pub fn helper_already(value: &str) -> String {
    format!("credential.helper is already {value}")
}

pub fn helper_kept(helpers: &[String]) -> String {
    format!(
        "credential.helper is already set ({}); left as it is.\n\
         To use Git Credential Manager instead, remove that setting and run this again.",
        helpers.join(", ")
    )
}

pub fn store_set(store: &str) -> String {
    format!("Set credential.credentialStore (global) to {store}")
}

pub fn unset(key: &str) -> String {
    format!("Removed {key} (global)")
}

pub fn cannot_unset(key: &str) -> String {
    format!("cannot remove {key} from the global configuration")
}

pub fn changed_since(key: &str) -> String {
    format!("{key} was changed since; left as it is")
}

pub fn removed(dir: &Path) -> String {
    format!("Removed {}", dir.display())
}

pub fn status_installed(version: &str, program: &Path) -> String {
    format!("Git Credential Manager {version}: {}", program.display())
}

pub fn status_helpers(helpers: &[String]) -> String {
    if helpers.is_empty() {
        "credential.helper: not set".to_string()
    } else {
        format!("credential.helper: {}", helpers.join(", "))
    }
}
