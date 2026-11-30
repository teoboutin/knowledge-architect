//! The fixtures of the tests of `klarch transcript`, which `path@testing@tests/transcript.rs` and
//! `path@testing@tests/transcript_redact.rs` share.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use crate::support::{run_with_env, Sandbox};
use std::path::{Path, PathBuf};

/// The directory that holds the transcripts' fixtures: this crate's.
pub fn transcript_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A copy of the mock `core` for the test `tag`, with the case `case` written outside it, its
/// `{{root}}` replaced by the copy's root; the copy, and the directory to hand as
/// `CLAUDE_CONFIG_DIR`, which goes with it.
pub fn transcript_case(case: &str, tag: &str) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
    let config = sandbox.outside("config");
    let from = transcript_dir().join("tests/transcripts").join(case);
    copy_rendered(&from, &config, &harness_root(&sandbox));
    // On Windows the `cwd` of a session whose directory is gone matches no root, per
    // `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`, so the worktree that a case
    // names is there.
    #[cfg(windows)]
    std::fs::create_dir_all(sandbox.path(".claude/worktrees/w1")).expect("a worktree's directory");
    (sandbox, config)
}

/// The root of a sandbox's project as the harness writes a `cwd`, in the text of a JSON string: with no
/// symbolic link in it, and on Windows with none of the verbatim prefix a canonical path holds there.
pub fn harness_root(sandbox: &Sandbox) -> String {
    let root = sandbox.dir.canonicalize().expect("the copy exists");
    let text = root.display().to_string();
    json_path(Path::new(text.strip_prefix(r"\\?\").unwrap_or(&text)))
}

/// A path as the text of a JSON string, where each `\` of Windows is an escape.
pub fn json_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\")
}

pub fn copy_rendered(from: &Path, to: &Path, root: &str) {
    std::fs::create_dir_all(to).expect("a fixture directory");
    for entry in std::fs::read_dir(from).expect("a fixture directory") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_rendered(&entry.path(), &target, root);
        } else {
            // Bytes, not text: a fixture may hold a line that is no UTF-8 on purpose.
            let bytes = std::fs::read(entry.path()).expect("a fixture file");
            let mut out = Vec::with_capacity(bytes.len());
            let mut rest = bytes.as_slice();
            while let Some(at) = rest.windows(8).position(|w| w == b"{{root}}") {
                out.extend_from_slice(&rest[..at]);
                out.extend_from_slice(root.as_bytes());
                rest = &rest[at + 8..];
            }
            out.extend_from_slice(rest);
            std::fs::write(&target, out).expect("a fixture copy");
        }
    }
}

/// One `transcript` run over a case, in a copy of the mock `core`.
pub fn transcript(case: &str, tag: &str, args: &[&str]) -> (String, String, i32) {
    let (sandbox, config) = transcript_case(case, tag);
    let mut all = vec!["transcript"];
    all.extend_from_slice(args);
    run_with_env(&sandbox.dir, &all, &[("CLAUDE_CONFIG_DIR", &config)])
}

/// The line numbers of the entries a text output of `show` prints, the subagents' included.
pub fn printed_lines(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with('['))
        .map(|l| l.split(' ').next().unwrap_or("").to_string())
        .collect()
}
