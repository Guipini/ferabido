// SPDX-License-Identifier: MIT
//! Diff drivers (gitattributes(5), "Generating diff text"): the shared
//! reading of the `diff` attribute and the `diff.<driver>.*` settings
//! ([`ferabido_porcelain::diff::driver`]) with the command line's errors, and
//! the temporary files of external diff programs.

use ferabido_attr::State;
use ferabido_config::ConfigSet;
use ferabido_porcelain::diff::driver as shared;

pub use shared::{DiffAttr, Driver};

use crate::Die;

fn die(e: ferabido_porcelain::diff::DiffError) -> Die {
    Die::from_error(&e)
}

/// Read the settings of driver `name`.
pub fn load(config: &ConfigSet, name: &str) -> Result<Driver, Die> {
    shared::load(config, name).map_err(die)
}

/// The drivers of one command, each read once.
#[derive(Default)]
pub struct Drivers(shared::Drivers);

impl Drivers {
    /// The meaning of a `diff` attribute state.
    pub fn resolve(&self, config: &ConfigSet, state: &State) -> Result<DiffAttr, Die> {
        self.0.resolve(config, state).map_err(die)
    }
}

/// Run textconv program `cmd` on `data` (written to a temporary file
/// whose name is the program's argument).
pub fn run_textconv(cmd: &str, data: &[u8], path: &[u8]) -> Result<Vec<u8>, ()> {
    let env = ferabido_config::ChildEnv::inherit();
    shared::run_textconv_named(cmd, data, path, &std::env::temp_dir(), &env).map_err(|_| ())
}
