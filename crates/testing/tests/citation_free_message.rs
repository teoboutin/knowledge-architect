//! Citation-free globs apply to documents alone.
mod support;
use support::Sandbox;

/// A copy of `minimal` whose manifest declares `[walk.citation-free]` with `table`,
/// staged.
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

/// Commit what the sandbox holds, staged, with `message`, and return the commit's SHA.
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

/// The claim: a commit message is matched by no glob of `[walk.citation-free]`, so a reference in
/// it is judged as anywhere else though a glob matches the name the message is judged under.
/// The glob also matches a walked file of that name, which holds no reference, so the tree passes.
/// Mutation checked, caught: in `commands::history`, the message judged under the commit's own
/// table, `primary.manifest.citation_free().clone()`, in place of an empty one.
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
