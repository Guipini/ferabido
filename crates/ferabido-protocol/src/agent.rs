// SPDX-License-Identifier: MIT
//! The `agent=` capability value.
//!
//! The version string and the agent live in `ferabido-version`, the single
//! source shared with `ferabido version`; this module re-exports them for
//! protocol code.

pub use ferabido_version::{GIT_COMPAT_VERSION, agent, agent_from, redact, sysname, version};
