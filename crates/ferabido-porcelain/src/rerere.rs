// SPDX-License-Identifier: MIT
//! rerere in a repository (git-rerere(1)): whether it is on, the
//! `MERGE_RR` file, and the parts of an [`ferabido_rerere::Host`] that only
//! need the index (the conflicted paths, the conflict text of a path).
//!
//! rerere is on with `rerere.enabled`, or while `rr-cache` exists in the
//! common directory and `rerere.enabled` is not set. `MERGE_RR` lives in
//! the git directory of the work tree. The command line and the facade
//! share this module; each brings its own [`ferabido_rerere::Host`] for the
//! work tree and the index writes.

use std::path::PathBuf;

use ferabido_config::ConfigSet;
use ferabido_diff::merge::{ConflictStyle, MergeOptions};
use ferabido_fs::{LockError, LockFile, LockOptions};
use ferabido_hash::{HashKind, ObjectId};
use ferabido_index::{Index, Stage};
use ferabido_rerere::{Cache, Conflicted, Host, RrEntry};

use crate::{Error, Repo, Result};

/// `corrupt MERGE_RR`.
pub const CORRUPT_MERGE_RR: &str = "corrupt MERGE_RR";

/// rerere set up for a repository.
pub struct Rerere {
    /// The `rr-cache` directory.
    pub cache: Cache,
    git_dir: PathBuf,
    /// `core.sharedRepository` of the repository.
    shared: ferabido_fs::SharedRepository,
}

impl Rerere {
    /// rerere of `repo`, `None` when it is off. Creates `rr-cache` when
    /// `rerere.enabled` is true.
    ///
    /// # Errors
    /// An invalid `rerere.enabled`; `rr-cache` cannot be created.
    ///
    /// ```no_run
    /// # fn f(repo: &ferabido_porcelain::Repo) -> ferabido_porcelain::Result<()> {
    /// if let Some(rr) = ferabido_porcelain::rerere::Rerere::open(repo)? {
    ///     println!("{} recorded conflicts pending", rr.read_merge_rr()?.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn open(repo: &Repo) -> Result<Option<Rerere>> {
        let git_dir = repo.setup.cwd.join(&repo.setup.git_dir);
        let root = repo.setup.cwd.join(&repo.setup.common_dir).join("rr-cache");
        let enabled = match repo.config.bool("rerere.enabled") {
            Ok(Some(b)) => b,
            Ok(None) => root.is_dir(),
            Err(e) => return Err(Error::from_source(&e)),
        };
        if !enabled {
            return Ok(None);
        }
        if !root.is_dir() {
            ferabido_fs::create_dir_all_shared(&root, repo.shared()).map_err(|e| {
                Error::fatal(format!(
                    "cannot mkdir {}: {}",
                    root.display(),
                    ferabido_messages::strerror(&e)
                ))
            })?;
        }
        Ok(Some(Rerere {
            cache: Cache::new(root),
            git_dir,
            shared: repo.shared(),
        }))
    }

    fn merge_rr_path(&self) -> PathBuf {
        self.git_dir.join("MERGE_RR")
    }

    /// Reads `MERGE_RR` (empty when missing).
    ///
    /// # Errors
    /// [`CORRUPT_MERGE_RR`] for a file that cannot be parsed.
    pub fn read_merge_rr(&self) -> Result<Vec<RrEntry>> {
        match std::fs::read(self.merge_rr_path()) {
            Ok(data) => ferabido_rerere::parse_merge_rr(&data)
                .map_err(|_| Error::fatal(CORRUPT_MERGE_RR.to_owned())),
            Err(_) => Ok(Vec::new()),
        }
    }

    /// Locks `MERGE_RR` for an update.
    ///
    /// # Errors
    /// The lock is held by someone else or cannot be created.
    pub fn lock(&self) -> std::result::Result<LockFile, LockError> {
        LockFile::acquire(self.merge_rr_path(), &LockOptions::new(self.shared))
    }

    /// Writes `MERGE_RR` through its lock.
    ///
    /// # Errors
    /// `unable to write rerere record`.
    pub fn write_merge_rr(&self, mut lock: LockFile, rr: &[RrEntry]) -> Result<()> {
        use std::io::Write as _;
        let data = ferabido_rerere::format_merge_rr(rr);
        lock.file_mut()
            .write_all(&data)
            .and_then(|()| lock.commit())
            .map_err(|e| {
                Error::fatal(format!(
                    "unable to write rerere record: {}",
                    ferabido_messages::strerror(&e)
                ))
            })
    }

    /// One pass of [`ferabido_rerere::rerere`] with `MERGE_RR` locked by
    /// `lock`: records the preimages of new conflicts, replays known
    /// resolutions and records the resolutions of conflicts resolved
    /// since; with `autoupdate` the replayed paths are staged.
    ///
    /// # Errors
    /// `MERGE_RR` cannot be read or written; a file of the cache cannot.
    pub fn update(
        &self,
        lock: LockFile,
        host: &mut dyn Host,
        hash: HashKind,
        autoupdate: bool,
    ) -> Result<()> {
        let mut entries = self.read_merge_rr()?;
        ferabido_rerere::rerere(&self.cache, &mut entries, host, hash, autoupdate)
            .map_err(|e| Error::fatal(ferabido_messages::strerror(&e)))?;
        self.write_merge_rr(lock, &entries)
    }

    /// `rerere clear` with `MERGE_RR` locked by `lock`.
    ///
    /// # Errors
    /// `MERGE_RR` cannot be read.
    pub fn clear(&self, lock: LockFile) -> Result<()> {
        let entries = self.read_merge_rr()?;
        ferabido_rerere::clear(&self.cache, &entries);
        let _ = std::fs::remove_file(self.merge_rr_path());
        lock.rollback();
        Ok(())
    }
}

/// `rerere.autoUpdate`.
#[must_use]
pub fn autoupdate(config: &ConfigSet) -> bool {
    config
        .bool("rerere.autoupdate")
        .ok()
        .flatten()
        .unwrap_or(false)
}

/// The conflicted paths of `index` for [`Host::conflicts`]: trackable
/// when both sides are regular files.
#[must_use]
pub fn conflicts(index: &Index) -> Vec<Conflicted> {
    let mut out: Vec<Conflicted> = Vec::new();
    for e in index.entries() {
        if e.stage() == Stage::MERGED {
            continue;
        }
        if out.last().is_none_or(|c| c.path != e.path()) {
            let stages = index.entries_for_path(e.path());
            let is_file = |s: Stage| stages.iter().any(|x| x.stage() == s && x.mode.is_file());
            out.push(Conflicted {
                path: e.path().to_vec(),
                trackable: is_file(Stage::OURS) && is_file(Stage::THEIRS),
            });
        }
    }
    out
}

/// The conflict of `path` as a merge of its stages left it, from the
/// index or, for a resolved path, from the resolve-undo records of
/// `index`; blobs read with `read`, `merge.conflictStyle` from `config`,
/// markers `marker_size` long.
pub fn conflict_text(
    index: &Index,
    read: &mut dyn FnMut(&ObjectId) -> Option<Vec<u8>>,
    config: &ConfigSet,
    path: &[u8],
    marker_size: usize,
) -> Option<Vec<u8>> {
    let mut stages: [Option<(u32, ObjectId)>; 3] = [None, None, None];
    let entries = index.entries_for_path(path);
    if entries.iter().any(|e| e.stage() != Stage::MERGED) {
        for e in entries {
            let s = usize::from(e.stage().get());
            if (1..=3).contains(&s) {
                stages[s - 1] = Some((e.mode.0, e.id));
            }
        }
    } else {
        let r = index
            .resolve_undo_records()
            .into_iter()
            .find(|r| r.path == path)?;
        stages = r.stages;
    }
    let mut blob = |s: &Option<(u32, ObjectId)>| -> Option<Vec<u8>> {
        match s {
            None => Some(Vec::new()),
            Some((mode, id)) => {
                if mode & 0o170000 != 0o100000 {
                    return None;
                }
                read(id)
            }
        }
    };
    stages[1]?;
    stages[2]?;
    let base = blob(&stages[0])?;
    let ours = blob(&stages[1])?;
    let theirs = blob(&stages[2])?;
    let style = config
        .string("merge.conflictstyle")
        .ok()
        .flatten()
        .and_then(|s| ConflictStyle::from_name(&s.to_string()))
        .unwrap_or_default();
    let opts = MergeOptions {
        style,
        marker_size,
        ours_label: b"ours",
        base_label: b"base",
        theirs_label: b"theirs",
        diff: ferabido_diff::merge::merge_diff_options(),
        ..Default::default()
    };
    ferabido_diff::merge::merge(&base, &ours, &theirs, &opts)
        .ok()
        .map(|r| r.content)
}
