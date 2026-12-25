//! What several tests of this package share.

use std::process::Command;

use knowledge_architect_git::REPOSITORY_VARIABLES;

/// `program` without the variables by which Git names the caller's repository in a hook. A test would
/// otherwise write into that repository. Cargo's runner removes them on Linux and macOS alone, per
/// `design@knowledge-architect@tests-apart-from-the-callers-git`.
pub fn apart_from_the_callers_git(program: &str) -> Command {
    let mut command = Command::new(program);
    for variable in REPOSITORY_VARIABLES {
        command.env_remove(variable);
    }
    command.env_remove("GIT_INDEX_FILE");
    command
}
