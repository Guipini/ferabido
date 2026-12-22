// SPDX-License-Identifier: MIT
//! `--wait-for-command`: a process that is started before its command is known.
//!
//! A host that runs many commands keeps a few of these ready, so that no
//! command waits for a process to start. The request comes on stdin: its
//! length (four bytes, little endian), then fields that each end in a NUL:
//! the number of arguments, the arguments, the directory, and the whole
//! environment as `NAME=value`. The process then behaves as if it had been
//! started so, runs that one command and exits. The end of stdin without a
//! request ends it.

use std::ffi::OsString;
use std::io::Read as _;

/// The flag, only as the first argument.
const FLAG: &str = "--wait-for-command";

/// A request larger than this is refused: Windows' own limits for a command
/// line and an environment are far below it.
const LONGEST: usize = 1 << 20;

/// The arguments to run with (`argv[0]` first), after the directory and the
/// environment of the request are in place; `None` when this is an ordinary
/// start. Must run before anything reads the environment or starts a thread.
pub fn for_command() -> Option<Vec<OsString>> {
    let mut own = std::env::args_os();
    let argv0 = own.next()?;
    if own.next()? != FLAG {
        return None;
    }
    let mut stdin = std::io::stdin().lock();
    let mut length = [0; 4];
    if stdin.read_exact(&mut length).is_err() {
        std::process::exit(0);
    }
    let length = u32::from_le_bytes(length) as usize;
    let mut body = vec![0; length.min(LONGEST)];
    if length > LONGEST || stdin.read_exact(&mut body).is_err() {
        refuse("the request is cut short or too long");
    }
    let Some((args, directory, environment)) = parse(&body) else {
        refuse("the request is not well formed")
    };
    if let Err(e) = std::env::set_current_dir(&directory) {
        refuse(&format!("cannot change to '{directory}': {e}"));
    }
    let old: Vec<OsString> = std::env::vars_os().map(|(name, _)| name).collect();
    // SAFETY: the process has only this thread so far.
    unsafe {
        for name in old {
            std::env::remove_var(name);
        }
        for (name, value) in environment {
            std::env::set_var(name, value);
        }
    }
    Some(std::iter::once(argv0).chain(args.into_iter().map(OsString::from)).collect())
}

/// Ends the process with a status no git command uses for an answer.
fn refuse(why: &str) -> ! {
    eprintln!("fatal: {FLAG}: {why}");
    std::process::exit(125)
}

type Request = (Vec<String>, String, Vec<(String, String)>);

fn parse(body: &[u8]) -> Option<Request> {
    let text = std::str::from_utf8(body).ok()?.strip_suffix('\0')?;
    let mut fields = text.split('\0');
    let count: usize = fields.next()?.parse().ok()?;
    let args: Vec<String> = fields.by_ref().take(count).map(String::from).collect();
    let directory = fields.next()?.to_string();
    let mut environment = Vec::new();
    for field in fields {
        // A name may start with `=` (Windows' own `=C:`), which is not set again.
        let (name, value) = field.split_once('=')?;
        if !name.is_empty() {
            environment.push((name.to_string(), value.to_string()));
        }
    }
    (args.len() == count).then_some((args, directory, environment))
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_request_is_read_whole_or_refused() {
        let (args, directory, environment) =
            parse(b"2\0log\0--format=%h %s\0C:/a b\0A=1\0B=x=y\0=C:=C:\\\0").unwrap();
        assert_eq!(args, ["log", "--format=%h %s"]);
        assert_eq!(directory, "C:/a b");
        assert_eq!(environment, [("A".into(), "1".into()), ("B".into(), "x=y".into())]);
        assert!(parse(b"").is_none());
        assert!(parse(b"3\0log\0C:/a\0").is_none());
        assert!(parse(b"1\0log\0C:/a\0NOVALUE\0").is_none());
        assert!(parse(b"1\0log\0C:/a").is_none());
        assert!(parse(b"x\0log\0C:/a\0").is_none());
    }
}
