// SPDX-License-Identifier: MIT
//! On Windows many files are looked at through listings of their
//! directories: the stat data must be what `lstat` says.

#![cfg(windows)]

use std::path::PathBuf;

use ferabido_hash::{HashKind, hash_object};
use ferabido_index::{AddOptions, Entry, Index, Stage};
use ferabido_worktree::stat::{
    Checker, FileStat, StatOptions, mode_from_metadata, stat_from_metadata,
};

/// Files changed, gone, of another type and spelled in another case, in
/// directories with many and with few of them.
#[test]
fn listed_files_have_their_lstat_data() {
    let top: PathBuf =
        std::env::temp_dir().join(format!("ferabido-listing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let names = [
        "a",
        "b.txt",
        "c",
        "gone",
        "folder now",
        "Case",
        "caf\u{e9}",
        "one/x",
        "two/x",
        "two/y",
        "many/1",
        "many/2",
        "many/3",
        "many/in/1",
        "many/in/2",
        "many/in/3",
        "many/z",
    ];
    let mut index = Index::new(HashKind::Sha1);
    for name in names {
        let path = top.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, name).unwrap();
        let meta = std::fs::symlink_metadata(&path).unwrap();
        let id = hash_object(HashKind::Sha1, "blob", name.as_bytes()).unwrap();
        let mode = mode_from_metadata(&meta, &StatOptions::default(), None).unwrap();
        let mut entry = Entry::new(name, Stage::MERGED, mode, id);
        entry.stat = stat_from_metadata(&meta);
        index.add(entry, AddOptions::default()).unwrap();
    }
    std::fs::write(top.join("many/2"), "longer than before").unwrap();
    std::fs::remove_file(top.join("gone")).unwrap();
    std::fs::remove_file(top.join("folder now")).unwrap();
    std::fs::create_dir(top.join("folder now")).unwrap();
    std::fs::rename(top.join("Case"), top.join("case")).unwrap();

    let checker = Checker::new(&top, HashKind::Sha1, StatOptions::default(), None);
    for threads in [1, 8] {
        let found = checker.preload(index.entries(), threads);
        for (entry, found) in index.entries().iter().zip(found) {
            let name = String::from_utf8_lossy(entry.path());
            let expected = checker.lstat(entry.path()).unwrap();
            assert_eq!(
                found,
                expected.as_ref().map(FileStat::from_metadata),
                "{name}"
            );
            assert_eq!(found.is_none(), name == "gone", "{name}");
        }
    }
    std::fs::remove_dir_all(&top).unwrap();
}
