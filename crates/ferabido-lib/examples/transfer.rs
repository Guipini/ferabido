// SPDX-License-Identifier: MIT
//! Clone a repository, then fetch from it with the server's messages
//! printed as `remote:` lines.
//!
//! `cargo run -p ferabido-lib --example transfer -- <url> <directory>`

use std::sync::Arc;

struct Lines;

impl ferabido::Messages for Lines {
    fn message(&self, _level: ferabido::MessageLevel, text: &str) {
        println!("remote: {text}");
    }
}

fn main() -> ferabido::Result<()> {
    let mut args = std::env::args().skip(1);
    let (Some(url), Some(dir)) = (args.next(), args.next()) else {
        eprintln!("usage: transfer <url> <directory>");
        std::process::exit(2);
    };
    let repo = ferabido::Repository::clone(
        &url,
        &dir,
        ferabido::CloneOptions::new().remote_messages(Arc::new(Lines)),
    )?;
    let cancel = ferabido::Cancel::new();
    let options = ferabido::FetchOptions::new()
        .credentials(ferabido::shared_credentials(repo.credential_helpers()))
        .remote_messages(Arc::new(Lines))
        .cancel(cancel);
    let outcome = repo.fetch("origin", options)?;
    for u in &outcome.updates {
        println!("{:?} {:?} -> {:?}", u.status, u.remote, u.local);
    }
    for remote in repo.remotes()? {
        println!("{} {:?}", remote.name, remote.urls);
    }
    Ok(())
}
