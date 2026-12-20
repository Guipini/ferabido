// SPDX-License-Identifier: MIT
//! The facade types that library hosts move into `spawn_blocking` must be
//! `Send` (ferabido-cove #66-#72, #268).

fn send<T: Send>() {}

#[test]
fn history_results_and_options_are_send() {
    send::<ferabido::CommitRange>();
    send::<ferabido::Divergence>();
    send::<ferabido::LastCommitOptions>();
    send::<ferabido::LastCommits>();
    send::<ferabido::LastCommitEntry>();
}

#[test]
fn forge_primitive_types_are_send() {
    // ferabido-cove #66
    send::<ferabido::NewCommit>();
    // ferabido-cove #68
    send::<ferabido::ArchiveOptions>();
    send::<ferabido::ArchiveSummary>();
    send::<ferabido::ArchiveFilter>();
    // ferabido-cove #70
    send::<ferabido::SignedPayload>();
    // ferabido-cove #71
    send::<ferabido::PickTreeOptions>();
    send::<ferabido::PickTree>();
    send::<ferabido::ReplayOptions>();
    send::<ferabido::ReplaySigner>();
    send::<ferabido::ReplayOutcome>();
    // ferabido-cove #72
    send::<ferabido::TreeApplyOutcome>();
    // ferabido-cove #268
    send::<ferabido::ConnectRequest>();
    send::<ferabido::Streams>();
    send::<std::sync::Arc<dyn ferabido::Connector>>();
    // ferabido-cove #994
    send::<ferabido::Resolver>();
    send::<ferabido::PoolMove>();
}

#[test]
fn proc_receive_types_are_send() {
    send::<ferabido::serve::ProcReceiveOutcome>();
    send::<ferabido::serve::ProcReceiveOk>();
}

#[test]
fn text_diff_types_are_send() {
    send::<ferabido::TextDiffOptions>();
    send::<ferabido::TextDiff>();
}

#[test]
fn quarantine_and_object_walk_types_are_send() {
    send::<ferabido::ListedObject>();
    send::<ferabido::LfsPointer>();
    send::<ferabido::RevListObjects<'static>>();
    send::<ferabido::LfsPointers<'static>>();
    send::<ferabido::serve::NewObject>();
    send::<ferabido::serve::NewObjects<'static>>();
    send::<ferabido::serve::QuarantineView<'static>>();
}
