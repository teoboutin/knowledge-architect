//! No glob of `[walk.citation-free]` applies to a commit message.
mod support;
use support::Sandbox;

/// A copy of `minimal` with `table` under `[walk.citation-free]`, staged.
fn declaring(tag: &str, table: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}\n[walk.citation-free]\n{table}\n"),
    );
    sandbox.stage();
    sandbox
}

/// Commits everything under `message` and returns the commit's identifier.
fn commit(sandbox: &Sandbox, message: &str) -> String {
    sandbox.stage();
    sandbox.git(&["commit", "-q", "-m", message]);
    let out = sandbox
        .git_command(&["rev-parse", "HEAD"])
        .output()
        .expect("git runs");
    String::from_utf8(out.stdout)
        .expect("a SHA")
        .trim()
        .to_string()
}

/// A message is parsed under the name `commit-message.md`. A glob that matches this name must not
/// forbid the citations of the message. The project holds a file of the same name, without a
/// citation, so that its tree passes.
#[test]
fn a_commit_message_is_matched_by_no_glob() {
    let sandbox = declaring("free-message", "all = [\"commit-message.md\"]");
    sandbox.write(
        "commit-message.md",
        "# A file named as a message is\n\nIt holds no citation.\n",
    );
    let base = commit(&sandbox, "The project is created\n");
    sandbox.write("notes.md", "# Notes\n\nA note.\n");
    commit(
        &sandbox,
        "A note is added\n\nIt follows `design@minimal@mock-anchor`.\n",
    );
    let (out, err, code) = sandbox.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{out}{err}");
}
