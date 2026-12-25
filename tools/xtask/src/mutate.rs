//! `cargo x mutate`: finds the root of the project and starts the published library. How to use it
//! is in `path@mutate@README.md`, and why it works so in `register@mutate@design`.

use crate::MANIFEST_NAME;
use knowledge_architect_gates::{process::complain, project_root};
use knowledge_architect_mutate::MutateCommand;
use std::process::ExitCode;

pub fn run(command: &MutateCommand) -> ExitCode {
    let Some(root) = std::env::current_dir()
        .ok()
        .and_then(|cwd| project_root(&cwd, MANIFEST_NAME))
    else {
        // 2 means that nothing ran, as in the library.
        complain(&format!(
            "xtask: not inside the project: no ancestor holds {MANIFEST_NAME}"
        ));
        return ExitCode::from(2);
    };
    knowledge_architect_mutate::run(&root, command)
}
