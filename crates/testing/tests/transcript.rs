//! `klarch transcript`, run as a caller runs it, over fixtures of Claude Code's transcripts, per
//! `design@transcript@transcript-command-reads-any-project`.
//!
//! Each test runs in a copy of a mock project under `path@testing@tests/projects/`, as the tests of
//! `path@testing@tests/binary.rs` do, with the transcripts written outside it.

#[path = "transcript/bounds.rs"]
mod bounds;
mod links;
#[path = "transcript/mapping.rs"]
mod mapping;
mod support;
mod transcript_fixtures;

use links::link_dir;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{klarch, project, run_with_env, Sandbox};
use transcript_fixtures::{
    copy_rendered, harness_root, json_path, printed_lines, transcript, transcript_case,
    transcript_dir,
};

/// A path under the transcripts' directory as `transcript` prints it, which is as the system writes it.
fn in_transcripts(rel: &str) -> String {
    rel.replace('/', std::path::MAIN_SEPARATOR_STR)
}

// ---- `transcript` ------------------------------------------------------------------------------
//
// The fixtures under `path@testing@tests/transcripts/` are Claude Code transcript directories, one per
// case, whose `cwd` fields hold `{{root}}`. Each run writes its case into a directory of its own,
// with `{{root}}` replaced by the root of its copy of the mock `core`, and runs the binary in that
// copy with `CLAUDE_CONFIG_DIR` pointed at the directory, so no test reads the machine's own
// transcripts. The mock gains no file: `transcript` reads nothing of the project but its root.

#[path = "transcript/classification.rs"]
mod classification;
#[path = "transcript/codex.rs"]
mod codex;
#[path = "transcript/discovery.rs"]
mod discovery;
#[path = "transcript/output.rs"]
mod output;

/// The session of the case `gaps` that holds the cut texts, named by a prefix of its `sessionId`:
/// its handle is one the case's other session carries too.
const GAPS_SESSION: &str = "9a9a9a9a-0000-0000-0000-000000000020";

/// A copy of the mock `core` for the test `tag`, with a transcript directory outside it holding each
/// `(path, text)` of `files`, `{{root}}` replaced by the copy's root; the copy, and the directory to
/// hand as `CLAUDE_CONFIG_DIR`, which goes with it.
fn transcript_config(tag: &str, files: &[(&str, &str)]) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
    let root = harness_root(&sandbox);
    let config = sandbox.outside("config");
    for (rel, text) in files {
        let path = config.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text.replace("{{root}}", &root)).expect("a file");
    }
    (sandbox, config)
}

/// One chain line of a session the owner opens with `text`, in the copy whose root replaces
/// `{{root}}`.
fn transcript_line(uuid: &str, session_id: &str, text: &str) -> String {
    format!(
        r#"{{"type":"user","uuid":"{uuid}","parentUuid":null,"sessionId":"{session_id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"{text}"}},"origin":{{"kind":"human"}}}}"#
    ) + "\n"
}
