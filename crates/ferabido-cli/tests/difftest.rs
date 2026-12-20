// SPDX-License-Identifier: MIT
//! Differential tests of the `ferabido` binary against the reference git.
//! See the `ferabido-difftest` crate documentation for the harness.

use ferabido_difftest::{Check, Fixture, Normalizer};

fn fixture() -> Fixture {
    Fixture::new().ferabido(env!("CARGO_BIN_EXE_ferabido"))
}

#[test]
fn version_exit_code() {
    fixture().compare(["--version"]).only_exit_code().run();
}

#[test]
fn version_subcommand_exit_code() {
    fixture().compare(["version"]).only_exit_code().run();
}

/// Full output of `--version`: the version number itself is an accepted
/// difference (CLEANROOM.md, "Version string").
#[test]
#[ignore = "ferabido does not print the `git version ...ferabido...` line yet"]
fn version_output() {
    fixture()
        .compare(["--version"])
        .checks(Check::OUTPUT)
        .normalize_stdout(Normalizer::version_line())
        .run();
}
