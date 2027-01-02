//! What `klarch transcript` answers over stored sessions written for these tests. Why it
//! answers so is in `design-area@transcript@general/the-transcripts`. The tests in
//! `path@testing@tests/transcript/program.rs` start the program, and the others call the library.

#[path = "transcript/bounds.rs"]
mod bounds;
mod links;
#[path = "transcript/mapping.rs"]
mod mapping;
mod support;
mod transcript_fixtures;

use knowledge_architect_transcript::Environment;
use links::link_dir;
use std::path::{Path, PathBuf};
use support::{project, Sandbox};
use transcript_fixtures::{
    copy_rendered, harness_root, json_path, printed_lines, stores, transcript, transcript_case,
    transcript_dir, transcript_in,
};

/// A path under the transcripts' directory as `transcript` prints it, which is as the system writes it.
fn in_transcripts(rel: &str) -> String {
    rel.replace('/', std::path::MAIN_SEPARATOR_STR)
}

// The cases under `path@testing@tests/transcripts/` are laid out as Claude Code stores its
// sessions, with `{{root}}` in the `cwd` fields. A run gets a copy of the mock `core`, whose root
// replaces `{{root}}`, and the case as its `CLAUDE_CONFIG_DIR`. `stores` and `run_with_env` also hide
// the Codex sessions of the machine, which a test that starts the program itself would read.

#[path = "transcript/classification.rs"]
mod classification;
#[path = "transcript/codex.rs"]
mod codex;
#[path = "transcript/discovery.rs"]
mod discovery;
#[path = "transcript/output.rs"]
mod output;
#[path = "transcript/program.rs"]
mod program;

/// The session of the case `gaps` that holds the cut texts, by its whole `sessionId`. Another
/// session of the case has the same first eight characters.
const GAPS_SESSION: &str = "9a9a9a9a-0000-0000-0000-000000000020";

/// A copy of the mock `core` with `files` written beside it, each a path and a text in which
/// `{{root}}` becomes the root of the copy. Returns the copy and the directory for
/// `CLAUDE_CONFIG_DIR`, which is removed with it.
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

/// A line that opens a session with `text` typed by the owner. `transcript_config` replaces its
/// `{{root}}`.
fn transcript_line(uuid: &str, session_id: &str, text: &str) -> String {
    format!(
        r#"{{"type":"user","uuid":"{uuid}","parentUuid":null,"sessionId":"{session_id}","timestamp":"2026-03-01T10:00:00.000Z","cwd":"{{{{root}}}}","version":"2.1.316","message":{{"role":"user","content":"{text}"}},"origin":{{"kind":"human"}}}}"#
    ) + "\n"
}
