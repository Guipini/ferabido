// SPDX-License-Identifier: MIT
//! `--word-diff[=<mode>]`, `--word-diff-regex`, `--color-words`: shared
//! with the library ([`ferabido_porcelain::diff::words`]).

pub use ferabido_porcelain::diff::words::*;

/// The colours of a word diff from the diff colours.
pub fn colors(c: &super::color::DiffColors) -> WordColors<'_> {
    WordColors {
        context: &c.context,
        meta: &c.meta,
        frag: &c.frag,
        func: &c.func,
        old: &c.old,
        new: &c.new,
    }
}
