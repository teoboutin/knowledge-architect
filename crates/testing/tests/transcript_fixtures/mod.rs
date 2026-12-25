//! The fixtures that the tests of `klarch transcript` share.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use crate::support::Sandbox;
use knowledge_architect::{cli::Command, klarch};
use knowledge_architect_transcript::{self as library, render, Environment, Project};
use std::path::{Path, PathBuf};

/// The directory of this crate, which holds tests/transcripts and tests/golden.
pub fn transcript_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A copy of the mock `core` with the case `case` written beside it, in which `{{root}}` becomes
/// the root of the copy. Returns the copy and the directory for `CLAUDE_CONFIG_DIR`, which is
/// removed with it.
pub fn transcript_case(case: &str, tag: &str) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(&format!("transcript-{tag}"), "core");
    let config = sandbox.outside("config");
    let from = transcript_dir().join("tests/transcripts").join(case);
    copy_rendered(&from, &config, &harness_root(&sandbox));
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

/// An environment where `config` is the directory of Claude Code, and nothing else is set. So a run
/// reads neither the sessions of Codex nor the home directory of this machine.
pub fn stores(config: &Path) -> Environment {
    Environment {
        windows: cfg!(windows),
        claude_config_dir: Some(config.into()),
        ..Environment::default()
    }
}

/// What `klarch transcript` prints with `args`, as stdout, stderr and the exit code, without starting
/// it. `root` is the root of a project with a manifest. The feature worktree of a `--branch` is not
/// looked up. That the program itself prints this and finds the project is tested in
/// `path@testing@tests/transcript/program.rs`.
pub fn transcript_in(
    root: &Path,
    environment: &Environment,
    args: &[&str],
) -> (String, String, i32) {
    let command = match klarch::parse([&["klarch", "transcript"], args].concat()) {
        Ok(Command::Transcript(args)) => args.verb,
        Ok(_) => unreachable!("the words name `transcript`"),
        Err(e) => return (String::new(), e.to_string(), e.exit_code()),
    };
    let form = command.form();
    let project = Project::Declared(root.to_path_buf());
    match library::transcript(&project, &command.into(), environment) {
        Ok(answer) => {
            let code = i32::from(!answer.found());
            (render::text(answer, form), String::new(), code)
        }
        Err(why) => (String::new(), format!("error: {why}\n"), 2),
    }
}

/// [`transcript_in`] a copy of the mock `core`, over a case.
pub fn transcript(case: &str, tag: &str, args: &[&str]) -> (String, String, i32) {
    let (sandbox, config) = transcript_case(case, tag);
    transcript_in(&sandbox.dir, &stores(&config), args)
}

/// How each printed entry of `show` opens: `[L4` for a line of the session, and the agent's id, as
/// in `[0000000b`, for a line of a subagent.
pub fn printed_lines(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with('['))
        .map(|l| l.split(' ').next().unwrap_or("").to_string())
        .collect()
}
