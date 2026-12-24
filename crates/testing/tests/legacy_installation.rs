//! Historical installation checks read the committed files without invoking an installer.
mod support;

use support::fixtures::{tiny_project_serving_claude, History};

const FINDING: &str = "the .gitignore files do not cover CLAUDE.local.md";
const COMMITTED: &str = "this commit holds CLAUDE.local.md";

/// The claim: a historical commit can hold a file outside the running version's
/// shipped set. Giving the per-commit inputs a shipped set failed the old range.
#[test]
fn commits_does_not_compare_installed_files() {
    let history = History::new("commit-installed");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    history.write(
        ".claude/agents/knowledge-architect-older.md",
        "an installed file of another version\n",
    );
    history.commit("An installed file of another version is committed\n");
    let (out, err, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a historical commit whose installed copy cites an entry, or a section of the
/// project's own CLAUDE.md, fails at the level `entries` declared in that commit. The original mutation skipped
/// the installed copies in `references::check` for `Judged::Commit`.
#[test]
fn commits_reads_the_installed_copies_at_the_level_entries() {
    const COPY: &str = ".claude/skills/knowledge-architect-review/SKILL.md";
    const ENTRY: &str = "`design@tiny@tiny-anchor`";
    const SECTION: &str = "`instructions@a-section`";
    let history = History::new("free-commits");
    tiny_project_serving_claude(&history);
    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &format!(
            "{manifest}\n[walk.citation-free]\nentries = [\".claude/skills/knowledge-architect-*/\"]\n"
        ),
    );
    let base = history.commit("The project is created\n");
    let text = std::fs::read_to_string(history.dir.join(COPY)).expect("the installed copy");
    history.write(
        COPY,
        &format!("{text}\nPlanted citations: {ENTRY} and {SECTION}.\n"),
    );
    history.commit("A copy cites an entry\n");
    let (out, err, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{out}{err}");
    for (span, why) in [
        (ENTRY, "names an entry of this project"),
        (SECTION, "names a section of this project"),
    ] {
        let reported = |l: &str| l.contains(&format!("{COPY}:")) && l.contains(span);
        assert!(out.lines().any(|l| reported(l) && l.contains(why)), "{out}");
    }
}

/// The claims: `commits` reports a judged commit whose tree holds the local instruction file, on
/// that commit alone, though the `.gitignore` files cover the file and the next commit untracks
/// it. And while the index tracks the file under rules that cover it, `commits` does not report
/// those rules as not covering it. Mutations checked: the condition
/// `matches!(source, Source::Commit(_))` of `local_document_committed` in `commit_tree` of
/// `path@check@src/commands/history/tree.rs` made `false`, caught; `--no-index` dropped from
/// `gitignore_files_cover` of `path@git@src/listing.rs`, caught.
#[test]
fn commits_reports_a_commit_that_holds_the_local_instruction_file() {
    let history = History::new("local-held");
    tiny_project_serving_claude(&history);
    history.commit("The project is created");
    history.write("CLAUDE.local.md", "# This machine\n");
    history.git(&["add", "-f", "CLAUDE.local.md"]);
    history.commit("The local file forced in");
    let (out, err, code) = history.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(COMMITTED).count(), 1, "{out}");
    assert!(!out.contains(FINDING), "{out}");
    history.git(&["rm", "-q", "--cached", "CLAUDE.local.md"]);
    history.commit("The local file untracked");
    let (out, err, code) = history.run(&["commits", "HEAD~2..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(out.matches(COMMITTED).count(), 1, "{out}");
    assert!(out.contains("CLAUDE.local.md"), "{out}");
    let (out, err, code) = history.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `commits` judges each commit of its range with the working tree's ignore rules, as
/// it asks every ignore question, so a commit fails on the finding while the working tree's
/// `.gitignore` lacks the line, and passes once it holds it, with no commit changed. Mutation
/// checked: `local_document_ignored: self.local_document_ignored` in `Assembly::inputs` of
/// `path@check@src/commands/history/tree.rs` made `local_document_ignored: None`; caught.
#[test]
fn commits_asks_the_working_tree_s_rules() {
    let history = History::new("local-commits");
    tiny_project_serving_claude(&history);
    history.commit("The project is created");
    history.write("notes/more.md", "# More\n");
    history.commit("A note");
    history.write(".gitignore", "/.knowledge-architect/worktrees/\n");
    let (out, err, code) = history.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(FINDING), "{out}");
    history.write(
        ".gitignore",
        "/.knowledge-architect/worktrees/\nCLAUDE.local.md\n",
    );
    let (out, err, code) = history.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 0, "{out}{err}");
}
