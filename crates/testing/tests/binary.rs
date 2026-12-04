//! `klarch`, run as a caller runs it, with no extension registered, per
//! `design@cli@the-commands-are-a-library-module`.
//!
//! The commands' mock projects sit under `path@testing@tests/projects/`, and a test runs in a copy of
//! one, since `"fixture"` is refused here: `klarch` links nothing of this crate, per
//! `design@check@checked-sentinel-values`.

mod links;
mod support;

use links::{link_dir, link_file};
use std::path::{Path, PathBuf};
use std::process::Command;
use support::{
    core_with_a_part, harnessed, klarch, pinned, project, run_in, run_with_env, source,
    worklist_issue, worklist_project, Sandbox,
};

/// Stdout, stderr and the exit code of one run in one mock project.
fn run(name: &str, args: &[&str]) -> (String, String, i32) {
    let project = project(name);
    project.run(args)
}

/// The same, with `PATH` replaced, which is how the missing-`git` case is stated.
fn run_with_path(dir: &Path, args: &[&str], path: &Path) -> (String, String, i32) {
    run_with_env(dir, args, &[("PATH", path)])
}

fn check(dir: &Path) -> (i32, String) {
    let out = Command::new(klarch())
        .arg("check")
        .current_dir(dir)
        .output()
        .expect("the knowledge binary runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

/// One git command in `dir`, with the variables that would point it elsewhere removed: a suite run
/// from a commit hook inherits them, and would otherwise write into the outer repository.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

#[test]
fn the_binary_passes_over_a_project_that_declares_only_what_it_reads() {
    // The smallest conformant mock, which declares no table but the built-in ones.
    let mock = project("core");
    let (code, out) = check(&mock.dir);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("checked: generated, registers, lists, references\n"),
        "{out}"
    );
    assert!(out.ends_with("PASSED: no findings\n"), "{out}");
}

/// `klarch` compiles in the directory of each Component whose library it links and whose
/// source is the checker's, so their fixtures are read as data,
/// per `design@check@checker-source-literals-are-data`. Over this checkout the summary names each
/// directory and counts their walked Rust files, whatever the run finds.
#[test]
fn the_binary_names_the_checker_s_directories_and_counts_the_files_under_them() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/testing sits two levels below the root");
    let (code, out) = check(checkout);
    assert_ne!(code, 2, "the check ran: {out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("checker source: "))
        .unwrap_or_else(|| panic!("no checker-source line in {out}"));
    let listing = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(checkout)
        .output()
        .expect("git lists the checkout");
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
    let count = |dir: &str| {
        listing
            .lines()
            .filter(|l| l.starts_with(dir) && l.ends_with(".rs") && !l.contains("/tests/projects/"))
            .count()
    };
    let dirs = [
        "crates/cli",
        "crates/check",
        "crates/git",
        "crates/cargo-reader",
        "crates/model",
        "crates/create",
        "crates/query",
        "crates/transcript",
    ];
    let counts = dirs.map(|dir| count(&format!("{dir}/")));
    assert!(counts.iter().all(|n| *n > 0), "{counts:?}");
    assert_eq!(
        line,
        format!(
            "checker source: {}, {} file(s) with string literals read as data",
            dirs.join(", "),
            counts.iter().sum::<usize>()
        )
    );
}

#[test]
fn the_binary_refuses_a_table_no_extension_of_it_claims() {
    let sandbox = project("core");
    let manifest = sandbox.path("knowledge-architect.toml");
    let mut text = std::fs::read_to_string(&manifest).expect("the mock manifest");
    text.push_str(
        "\n[rules]\ndir = \"r\"\ntext = \"t\"\nbody-starts-at = 0\nversion = \"v\"\n\
         past = \"p\"\nmanifest = \"m\"\n",
    );
    std::fs::write(&manifest, text).expect("the manifest written");
    sandbox.stage();
    let (code, out) = check(&sandbox.dir);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("phase 1: 1 finding(s)"), "{out}");
    assert!(
        out.contains("[rules] is a table no extension of this binary reads"),
        "{out}"
    );
}

const FIRST_ISSUE: &str = "\
---
kind: defect
---
# The first thing outstanding

## Summary

A body, so the entry is an entry.
";

const SECOND_ISSUE: &str = "\
---
kind: todo
---
# The second thing outstanding

## Summary

Another body, and a reference nothing defines: `design@minimal@no-such-decision`.
";

/// PLANTED: one entry declaring `kind` twice, so the block is refused and the row has no kind.
const TWO_KINDS: &str = "\
---
kind: defect
kind: todo
---
# The entry that declares two kinds

## Summary

Two values for one thing, and whichever reader looks first decides.
";

const ONE_TRIPWIRE: &str = "\
# Tripwires

## Guarding the fixture's own decision `##a-fixture-tripwire`

**Fires when:** a condition the fixture names is met, guarding `design@minimal@mock-anchor`.
**Response:** reopen it.
";

/// The `walk: n file(s)` count out of a summary block.
fn walked_count(stdout: &str) -> usize {
    let line = stdout
        .lines()
        .find(|l| l.starts_with("walk: "))
        .unwrap_or_else(|| panic!("the summary block names the walked-file count: {stdout}"));
    line.trim_start_matches("walk: ")
        .split(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("a number: {line}"))
}

/// A reference to a decision no home defines, for a document to carry.
const DANGLING: &str = "# Another mock document\n\nIt points at `design@minimal@no-such-thing`.\n";

// ---------------------------------------------------------------------------------------
// Commit messages: `commits`
// ---------------------------------------------------------------------------------------

/// A throwaway repository holding a project the checks find nothing wrong with.
///
/// **The mock projects under `path@testing@tests/projects/` are not used here.** A commit whose
/// tree fails fails the range, and `dirhome` is the mock over which every family
/// runs and finds nothing — so a copy of it could serve as a base. The project below is written out anyway, because each test
/// below states the exact findings its commits carry, and a mock's contents are shared with
/// every other test over it: a document added here for one commit's sake would move another
/// test's counts.
struct History {
    /// The project's own directory, which is where every command is run.
    dir: PathBuf,
    /// The repository's root, which is `dir` unless the project is vendored under it. It is removed
    /// when dropped.
    repo: tempfile::TempDir,
}

impl History {
    fn new(tag: &str) -> Self {
        Self::at(tag, "")
    }

    /// The same, with the project `under` a subdirectory of its repository.
    ///
    /// A project vendored that way is what the manifest's `find` already supports, and every
    /// git question the per-commit read asks has to be answered project-relative rather than
    /// repository-relative.
    fn at(tag: &str, under: &str) -> Self {
        let repo =
            tempfile::TempDir::with_prefix(format!("klarch-{tag}-")).expect("a scratch directory");
        let dir = if under.is_empty() {
            repo.path().to_path_buf()
        } else {
            repo.path().join(under)
        };
        std::fs::create_dir_all(&dir).expect("a temporary directory");
        let history = History { dir, repo };
        history.git(&["init", "-q"]);
        // An identity in the repository's own configuration, not the machine's: a fixture
        // that read the developer's would fail wherever none is set, which is every runner.
        history.git(&["config", "user.name", "fixture"]);
        history.git(&["config", "user.email", "fixture@example.invalid"]);
        history
    }

    /// One git command at the REPOSITORY root, which is where `init`, `add` and `commit`
    /// belong: `add -A` run inside a subdirectory stages that subdirectory alone.
    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(self.repo.path())
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Write a file into the project; a manifest is written pinned to this binary's version.
    fn write(&self, rel: &str, text: &str) {
        if rel == "knowledge-architect.toml" {
            self.write_bytes(rel, pinned(text).as_bytes());
        } else {
            self.write_bytes(rel, text.as_bytes());
        }
    }

    /// The same, for bytes that are not text: a blob the walk reads as a document.
    fn write_bytes(&self, rel: &str, bytes: &[u8]) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent directory");
        std::fs::write(&path, bytes).expect("a written fixture file");
    }

    fn remove(&self, rel: &str) {
        std::fs::remove_file(self.dir.join(rel)).expect("a fixture file to delete");
    }

    fn run(&self, args: &[&str]) -> (String, String, i32) {
        run_in(&self.dir, args)
    }

    /// Regenerate the indexes, stage everything, and commit with this message.
    ///
    /// The indexes are regenerated first because the `generated` family compares their text: a
    /// commit that adds or deletes a register entry and leaves the index alone has a tree
    /// that fails, and every such commit would fail the range for its tree rather than for
    /// what the test planted.
    fn commit(&self, message: &str) -> String {
        // **Staged, then regenerated, then staged again.** The walk is git's listing, so a
        // deleted file the index still holds is walked and its register entry still counted:
        // regenerating before the deletion is staged writes the listing the tree no longer
        // has. A tree whose manifest this tool refuses to load regenerates no index, and neither
        // does a tree that stops at phase 2, such as one holding a symlink; tests commit both
        // shapes on purpose, so the run's own code is not asserted.
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        self.run(&["index"]);
        self.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        let file = self.repo.path().join("message.txt");
        std::fs::write(&file, message).expect("a message file");
        let path = file.to_string_lossy().into_owned();
        // `--allow-empty`, because a test commits a message over a tree it did not change:
        // the subject here is the message, and a tree edit per commit would be noise the
        // reader has to discount.
        self.git(&[
            "commit",
            "-q",
            "--allow-empty",
            "--cleanup=verbatim",
            "-F",
            &path,
        ]);
        std::fs::remove_file(&file).expect("the message file leaves the tree");
        let out = Command::new("git")
            .args(["rev-parse", "--short=7", "HEAD"])
            .current_dir(self.repo.path())
            .output()
            .expect("git runs");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}

/// A plan document holding every section a spec or a milestone's README owes, each empty but
/// those `sections` fills, as `(title, body)` pairs. Its Threads and Arguments are its
/// `deliberation.md`'s, which a README.md may not hold.
fn plan_document(title: &str, intro: &str, sections: &[(&str, &str)]) -> String {
    const OWED: [&str; 18] = [
        "Status and audience",
        "How the work is done",
        "Names",
        "What the work is",
        "What is already decided",
        "Criteria",
        "New names, in one place",
        "Decided design",
        "Mapping tables",
        "Losing alternatives",
        "Readings",
        "Premortem",
        "Acceptance criteria",
        "Implementation sequence",
        "Order rationale",
        "Defaults awaiting the owner",
        "Harvest",
        "Later consequences",
    ];
    let mut out = format!("# {title}\n\n{intro}\n");
    for owed in OWED {
        let body = sections
            .iter()
            .find(|(t, _)| *t == owed)
            .map(|(_, b)| *b)
            .unwrap_or("None.");
        out.push_str(&format!("\n## {owed}\n\n{body}\n"));
    }
    out
}

/// A slice spec holding every section a slice owes, each empty.
fn slice_document(title: &str) -> String {
    let mut out = format!("# {title}\n");
    for owed in [
        "Builds",
        "Claims",
        "Audit subjects",
        "Fails alone on",
        "Premises that expire",
    ] {
        out.push_str(&format!("\n## {owed}\n\nNone.\n"));
    }
    out
}

/// Everything a project owes, written out, with one design slug and one issue entry.
///
/// `unloadable` writes a `[project]` key the grammar does not know, so the manifest does not
/// load and the commit fails the range.
fn tiny_project(history: &History, unloadable: bool) {
    let unknown = if unloadable { "no-such-key = []\n" } else { "" };
    history.write(
        "knowledge-architect.toml",
        &format!(
            "[project]\nname = \"tiny\"\ncomponents = []\n{unknown}\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
             [agents]\nharness = []\n"
        ),
    );
    history.write(
        "README.md",
        "# tiny\n\nA project a test builds so a commit has a tree with nothing wrong in it.\n",
    );
    history.write(
        "CLAUDE.md",
        "# tiny\n\nNothing here holds of any code: this project has none.\n",
    );
    history.write(
        "docs/design.md",
        "# tiny — design\n\n### A decision this project records `##tiny-anchor`\n\n\
         It exists so that a message has something to name.\n",
    );
    history.write(
        "docs/goals.md",
        "# Goals — tiny\n\n## Be committed, so a message has a tree `##tiny-goal`\n\n\
         The one goal of this project.\n",
    );
    history.write(
        "docs/principles.md",
        "# Principles — tiny\n\nNo principle yet.\n",
    );
    history.write(
        "docs/tripwires.md",
        "# Tripwires — tiny\n\n## Guarding `design@tiny@tiny-anchor` `##tiny-tripwire`\n\n\
         **Fires when:** the project stops being committed.\n**Response:** reopen it.\n",
    );
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\nNothing has lost yet.\n",
    );
    history.write(
        "docs/open-issues/README.md",
        "# Open issues — tiny\n\nOne file per entry; the listing beside this file is generated.\n",
    );
    history.write(
        "docs/open-issues/a-closable-issue.md",
        "---\nkind: observation\n---\n# A closable issue\n\n## Summary\n\n\
         An entry a commit can delete.\n\n## Details\n\n### What\n\n\
         This entry exists to be closed.\n\n### Why it matters\n\n\
         A message naming a deleted entry resolves against the parent tree or against nothing.\n\n\
         ### What would close it\n\nThe commit that deletes this file.\n",
    );
    // The plans layout every project carries, holding no plan document; `commit` generates
    // the two indexes.
    history.write(
        "docs/plans/README.md",
        "# Plans — tiny\n\nNo plan document is open.\n",
    );
    history.write(
        "docs/plans/specs/README.md",
        "# Specs — tiny\n\nOne directory per spec; the listing beside this file is generated.\n",
    );
    history.write(
        "docs/plans/milestones/README.md",
        "# Milestones — tiny\n\nOne directory per milestone; the listing beside this file is \
         generated.\n",
    );
}

/// The claim: a definition-site defect alone stops the run at phase 3, and the references
/// that would dangle because of it are not judged.
#[test]
fn a_definition_site_defect_stops_the_run_at_phase_three() {
    let sandbox = Sandbox::seeded(
        "phase-three",
        "dirhome",
        &[(
            "docs/design/misplaced.md",
            "# Misplaced\n\n#### Too deep `##too-deep`\n\nIt points at `design@dirhome@too-deep`.\n",
        )],
    );
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("phase 3:") && stdout.contains("phase 4 was not judged"),
        "{stdout}"
    );
    assert!(
        stdout.contains("`##too-deep` is written at a level-4 heading"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("is referenced") && !stdout.contains("not linked from"),
        "no phase-4 finding: {stdout}"
    );
}

/// The claim: a symlink at a walked name is read as no document and is a phase-2 finding,
/// `check` and `commits` agree on it by the mode git records, and a `skip-files` row keeps it.
#[test]
fn a_symlink_is_a_phase_two_finding_in_both_readers_and_a_skip_row_keeps_it() {
    let sandbox = Sandbox::new("symlink", "minimal");
    link_file("a.md", sandbox.path("notes/link.md"));
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("phase 2: 1 finding(s)") && stdout.contains("`notes/link.md` is a symlink"),
        "{stdout}"
    );
    // Untracked, the same: the kind is read off the working tree where the index has none.
    let untracked = Sandbox::new("symlink-untracked", "minimal");
    link_file("a.md", untracked.path("notes/link.md"));
    let (stdout, _, code) = untracked.run(&["check"]);
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.contains("`notes/link.md` is a symlink"), "{stdout}");

    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            "skip-files = [\"notes/link.md\", \"notes/generated.md\"]",
        ),
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(!stdout.contains("link.md"), "{stdout}");
}

/// The claim: a symlink at a generated path is told to leave and the file to be generated in its
/// place, not to be replaced by its target or kept by a walk row, in both readers; and the
/// repair it names makes each reader pass.
#[test]
fn a_symlink_at_a_generated_path_is_told_to_make_way_for_the_generated_file() {
    let sandbox = Sandbox::new("symlink-generated", "dirhome");
    commit_all(&sandbox, "the base");
    let index = sandbox.path("docs/open-issues/index.md");
    std::fs::remove_file(&index).expect("the index removed");
    link_file("README.md", &index);
    sandbox.stage();
    for args in [&["check"][..], &["check", "--staged"][..]] {
        let (out, _, code) = sandbox.run(args);
        assert_eq!(code, 1, "{args:?}: {out}");
        assert!(
            out.contains("`docs/open-issues/index.md` is a symlink where a generated file belongs"),
            "{args:?}: {out}"
        );
        assert!(
            out.contains(
                "→ remove the link, from the index too where it is staged, then write the \
                 generated file in its place"
            ),
            "{args:?}: {out}"
        );
        assert!(!out.contains("skip-files"), "{args:?}: {out}");
    }

    // `-f`, since the link is staged over the committed file.
    sandbox.git(&["rm", "-q", "-f", "docs/open-issues/index.md"]);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 0, "{out}");
    let (out, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}");
}

/// The claim: a submodule's gitlink is a phase-2 finding naming it, and an `exclude` row is
/// the declared silence. The entry is written straight into the index, since a submodule
/// needs no checkout to be one.
#[test]
fn a_gitlink_is_a_phase_two_finding_and_an_exclude_row_declares_the_silence() {
    let history = History::new("gitlink");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // A gitlink names a commit, which need not be reachable; the empty directory is what an
    // uninitialised submodule looks like, and what keeps the staging step from removing it.
    std::fs::create_dir_all(history.dir.join("vendor/sub")).expect("the submodule's place");
    history.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        "160000,e69de29bb2d1d6434b8b29ae775ad8c2e48c5391,vendor/sub",
    ]);
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("phase 2: 1 finding(s)") && stdout.contains("`vendor/sub` is a submodule"),
        "{stdout}"
    );
    let sha = history.commit("A submodule is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "{sha} failed: its tree stops at phase 2 with 1 finding(s)"
        )),
        "the two readers agree: {stdout}"
    );

    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace("exclude = []", "exclude = [\"vendor/sub\"]"),
    );
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

/// The claim: a committed symlink at a walked name is one phase-2 finding in `commits` too,
/// read off the tree's mode, and is walked as no document there either.
#[test]
fn a_committed_symlink_is_one_phase_two_finding_in_commits() {
    let history = History::new("commit-symlink");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    link_file("design.md", history.dir.join("docs/link.md"));
    let sha = history.commit("A symlink is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "{sha} failed: its tree stops at phase 2 with 1 finding(s)"
        )),
        "one finding, the symlink, and not a second for a document nothing could read: {stdout}"
    );
}

#[test]
fn check_takes_no_selection() {
    // Every check runs on every run, in the phases; a selection would cut across them.
    let (stdout, stderr, code) = run("planted", &["check", "--only", "references"]);
    assert!(stderr.contains("--only"), "{stderr}");
    assert!(stdout.is_empty(), "nothing was checked: {stdout}");
    assert_eq!(code, 2, "{stderr}");
}

#[test]
fn no_subcommand_is_not_success() {
    // A tool whose default is to exit 0 having done nothing is the silent false negative
    // every check here exists to prevent.
    let (_, stderr, code) = run("planted", &[]);
    assert_eq!(code, 2, "{stderr}");
}

/// The verdict counts what was printed, and the count is the exit code's own predicate.
///
/// A count tracked beside the findings could disagree with the list and with the exit code.
/// This reads both off the same run and compares them, so a second source of truth for
/// "did it fail" cannot be introduced without failing here.
#[test]
fn the_verdict_counts_the_findings_it_printed() {
    let (stdout, _, code) = run("planted", &["check"]);
    let last = stdout.lines().rfind(|l| !l.is_empty()).unwrap();
    let claimed: usize = last
        .trim_start_matches("FAILED: ")
        .trim_end_matches(" findings above")
        .trim_end_matches(" finding above")
        .parse()
        .unwrap_or_else(|_| panic!("the verdict names a count: {last:?}"));

    // A finding is two lines: the finding, then its indented `→` action. Counting the actions
    // counts the findings without parsing the finding lines themselves.
    let printed = stdout
        .lines()
        .filter(|l| l.trim_start().starts_with('→'))
        .count();
    assert_eq!(
        claimed, printed,
        "the verdict counts what was printed: {stdout}"
    );
    assert!(
        claimed > 0 && code == 1,
        "a nonzero count means failure: {stdout}"
    );
}

/// The claim: `issues` prints one row per issue entry with the five columns in order, and each
/// filter keeps only what it names.
///
/// Recorded mutation, `cargo mutate run` over `path@check@src/commands/mod.rs`: turning the `--kind`
/// filter's `is_none_or` into `is_some_and` empties every unfiltered listing, and turning the
/// row's `metadata` cell into a constant makes every kind read alike. Both are caught here.
#[test]
fn issues_lists_one_row_per_entry_and_each_filter_keeps_what_it_names() {
    let sandbox = Sandbox::new("issues", "minimal");
    // The fixture's own entries are replaced, so the rows below are this test's.
    std::fs::remove_file(sandbox.path("docs/open-issues/the-mock-has-one-issue.md"))
        .expect("the fixture's own entry");
    std::fs::remove_file(sandbox.path("notes/open-issues/the-notes-are-not-a-component.md"))
        .expect("the fixture's own entry");
    sandbox.write("docs/open-issues/the-first-thing.md", FIRST_ISSUE);
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);
    sandbox.write("notes/open-issues/two-kinds.md", TWO_KINDS);
    sandbox.write("docs/tripwires.md", ONE_TRIPWIRE);
    sandbox.stage();

    let (all, stderr, code) = sandbox.run(&["issues"]);
    assert_eq!(code, 0, "{stderr}");
    let rows: Vec<&str> = all.lines().collect();
    assert_eq!(
        rows[0].split_whitespace().collect::<Vec<_>>(),
        vec!["kind", "anchor", "id", "title", "last", "change"],
        "{all}"
    );
    // Sorted by kind then id, so `-` (the refused block) comes before `defect` before `todo`.
    assert_eq!(rows.len(), 4, "{all}");
    assert!(rows[1].starts_with("-  "), "{all}");
    assert!(rows[1].contains("two-kinds"), "{all}");
    assert!(rows[2].starts_with("defect"), "{all}");
    assert!(rows[3].starts_with("todo"), "{all}");
    // The anchor column tells the two instances apart.
    assert!(rows[1].contains("notes"), "{all}");
    assert!(rows[2].contains("minimal"), "{all}");
    // No tripwire is an issue.
    assert!(!all.contains("Guarding the fixture"), "{all}");

    let (one_kind, _, code) = sandbox.run(&["issues", "--kind", "todo"]);
    assert_eq!(code, 0, "{one_kind}");
    assert_eq!(one_kind.lines().count(), 2, "{one_kind}");
    assert!(one_kind.contains("the-second-thing"), "{one_kind}");

    let (one_anchor, _, code) = sandbox.run(&["issues", "notes"]);
    assert_eq!(code, 0, "{one_anchor}");
    assert_eq!(one_anchor.lines().count(), 2, "{one_anchor}");
    assert!(one_anchor.contains("two-kinds"), "{one_anchor}");

    let (searched, _, code) = sandbox.run(&["issues", "second"]);
    assert_eq!(code, 0, "{searched}");
    assert_eq!(searched.lines().count(), 2, "{searched}");
    assert!(searched.contains("the-second-thing"), "{searched}");

    // No row is a negative answer, and the header still says what was looked for.
    let (none, _, code) = sandbox.run(&["issues", "nothing-matches-this"]);
    assert_eq!(code, 1, "{none}");
    assert!(
        none.contains("kind") && none.contains("(no entry)"),
        "{none}"
    );
}

/// `anchors` prints every anchor a project has, of every kind, each register a declared anchor
/// carries with its home, and exits 0 when every home it prints exists. `planted` is clean
/// through phase 2 and holds every kind: two Components, a location, the plans directory, a
/// milestone and a spec.
#[test]
fn anchors_lists_every_anchor_kind_with_its_homes() {
    let (out, stderr, code) = run("planted", &["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for (name, kind) in [
        ("planted", "component"),
        ("widget", "component"),
        ("agent-config", "location"),
        ("plans", "plans"),
        ("m-one", "milestone"),
        ("a-spec", "spec"),
    ] {
        assert!(
            out.lines()
                .any(|l| l.split_whitespace().take(2).eq([name, kind])),
            "no line for the {kind} `{name}`:\n{out}"
        );
    }
    // A register line names its home as the tree holds it.
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["issue", "agent-config/open-issues/"])),
        "{out}"
    );
    assert!(!out.contains("missing"), "{out}");
    // The root Component's path is `.`; `plans` lists its two homes; a milestone and a spec
    // list no register, since their items live in the plan's own documents.
    assert!(out.lines().any(|l| l == "planted  component  ."), "{out}");
    let after = |head: &str| {
        out.split('\n')
            .skip_while(|l| !l.starts_with(head))
            .skip(1)
            .take_while(|l| l.starts_with("  "))
            .map(str::trim)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        after("plans "),
        [
            "spec  docs/plans/specs/",
            "milestone  docs/plans/milestones/"
        ],
        "{out}"
    );
    assert!(after("m-one ").is_empty(), "{out}");
    assert!(after("a-spec ").is_empty(), "{out}");
    // A spec and a milestone are each listed at its directory; a slice, live or harvested, is
    // no anchor, so no line names it.
    assert!(
        out.lines()
            .any(|l| l == "a-spec  spec  docs/plans/specs/a-spec"),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l == "m-one  milestone  docs/plans/milestones/m-one"),
        "{out}"
    );
    assert!(
        !out.contains("a-step") && !out.contains("a-landed-step"),
        "{out}"
    );
}

/// The claim: `show` prints an item wherever its document sits in the plan's directory, with
/// every reference to it: one of a spec's deliberation.md, cited from its README.md, and one a
/// harvested slice defines, read from its frozen file and cited from a live slice's README.md.
/// Mutation checked: `.chain(model.frozen())` dropped from `records` in
/// `path@model@src/records.rs`, which prints the harvested item as resolving to nothing.
#[test]
fn show_prints_an_item_of_any_file_of_a_plan_s_directory_with_its_citers() {
    for (reference, site, citer) in [
        (
            "thread@a-spec@one-thing",
            "docs/plans/specs/a-spec/deliberation.md:5",
            "docs/plans/specs/a-spec/README.md:",
        ),
        (
            "thread@a-milestone@landed-thread",
            "docs/plans/milestones/a-milestone/harvested/a-landed-step/deliberation.md:5",
            "docs/plans/milestones/a-milestone/a-step/README.md:",
        ),
    ] {
        let (out, stderr, code) = run("dirhome", &["show", reference]);
        assert_eq!(code, 0, "{reference}: {out}{stderr}");
        assert!(
            out.lines().next() == Some(&format!("{reference}  {site}")),
            "{reference}: {out}"
        );
        assert!(
            out.lines()
                .skip_while(|l| *l != "referenced at:")
                .any(|l| l.trim_start().starts_with(citer)),
            "{reference}: {out}"
        );
    }
}

/// A heading register's home in its directory shape is printed as the directory, and a
/// conformant project exits 0. `dirhome` keeps its design and goals homes as directories.
#[test]
fn anchors_prints_a_heading_register_s_directory_home() {
    let (out, stderr, code) = run("dirhome", &["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for (register, home) in [("design", "docs/design/"), ("goal", "docs/goals/")] {
        assert!(
            out.lines()
                .any(|l| l.split_whitespace().eq([register, home])),
            "{out}"
        );
    }
}

/// A heading register's directory with no README is still its home, as `check` judges it: the
/// absent README is a finding of its own, not a missing home.
#[test]
fn anchors_prints_a_directory_home_without_its_readme() {
    let sandbox = Sandbox::new("anchors-no-readme", "dirhome");
    std::fs::remove_file(sandbox.path("docs/design/README.md")).expect("the README is there");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["design", "docs/design/"])),
        "{out}"
    );
}

/// A file register's directory is its home when it holds an entry and nothing else, the entry in
/// a group: the directory is what `check` judges, not its README, its index, its register.toml or
/// a top-level file, and the absent README is a finding of its own.
#[test]
fn anchors_prints_a_file_register_s_home_holding_only_a_grouped_entry() {
    let sandbox = Sandbox::new("anchors-file-grouped-only", "dirhome");
    for file in [
        "README.md",
        "index.md",
        "register.toml",
        "an-ungrouped-entry.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
}

/// A Directory register's directory with no README and no index is still its home, as for a
/// file register's.
#[test]
fn anchors_prints_a_directory_register_s_home_without_its_readme() {
    let sandbox = Sandbox::new("anchors-milestones-no-readme", "dirhome");
    for file in ["README.md", "index.md"] {
        std::fs::remove_file(sandbox.path(&format!("docs/plans/milestones/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["milestone", "docs/plans/milestones/"])),
        "{out}"
    );
}

/// A home directory that holds its README alone is held: the README is a file under it.
#[test]
fn anchors_prints_a_home_holding_only_its_readme() {
    let sandbox = Sandbox::new("anchors-readme-only", "dirhome");
    for file in [
        "index.md",
        "register.toml",
        "an-ungrouped-entry.md",
        "housekeeping/a-grouped-entry.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/open-issues/{file}")))
            .expect("the file is there");
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
}

/// A sibling directory whose name only begins with the home's name is not the home: the issue
/// directory renamed with a suffix leaves the home missing.
#[test]
fn anchors_does_not_take_a_sibling_with_the_home_s_prefix_for_the_home() {
    let sandbox = Sandbox::new("anchors-prefix-sibling", "dirhome");
    std::fs::rename(
        sandbox.path("docs/open-issues"),
        sandbox.path("docs/open-issues-old"),
    )
    .expect("the directory is there");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "missing"])),
        "{out}"
    );
}

/// A heading register held in both shapes prints both, as `check` reports the pair.
#[test]
fn anchors_prints_both_shapes_of_a_heading_home() {
    let sandbox = Sandbox::new("anchors-both", "dirhome");
    sandbox.write("docs/design.md", "# Design\n");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["design", "docs/design.md", "docs/design/"])),
        "{out}"
    );
}

/// A home the tree does not hold is printed `missing`, and the run is a negative answer, exit
/// 1, per `design@cli@exit-code-ladder`. `unsound` plants a location whose issue directory is
/// not there.
#[test]
fn anchors_marks_a_missing_home_and_exits_one() {
    let (out, stderr, code) = run("unsound", &["anchors"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let location = out
        .split("\n")
        .skip_while(|l| !l.starts_with("agent-config "))
        .nth(1)
        .unwrap_or_default();
    assert_eq!(
        location.split_whitespace().collect::<Vec<_>>(),
        ["issue", "missing"],
        "{out}"
    );
    // A heading register's missing home: the widget's tripwire home is not there.
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["tripwire", "missing"])),
        "{out}"
    );
}

/// The claim: `--group` keeps the rows whose entry sits in the group it names, and drops the
/// ungrouped ones.
///
/// The only grouped ISSUE instance in any mock is `dirhome`'s, and it is read in a copy
/// of it. Both directions are asserted, because a filter that
/// dropped every row would satisfy a test that only checked the grouped entry was gone.
#[test]
fn issues_group_filter_keeps_the_entries_of_the_group_it_names() {
    let (all, stderr, code) = run("dirhome", &["issues"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(all.contains("a-grouped-entry"), "{all}");
    assert!(all.contains("an-ungrouped-entry"), "{all}");

    let (grouped, _, code) = run("dirhome", &["issues", "--group", "housekeeping"]);
    assert_eq!(code, 0, "{grouped}");
    assert!(grouped.contains("a-grouped-entry"), "{grouped}");
    assert!(!grouped.contains("an-ungrouped-entry"), "{grouped}");

    // A group the instance does not declare keeps nothing, and no row is exit 1.
    let (none, _, code) = run("dirhome", &["issues", "--group", "no-such-group"]);
    assert_eq!(code, 1, "{none}");
    assert!(!none.contains("a-grouped-entry"), "{none}");
}

/// The claim: `tripwires` prints the references each entry carries, `--guarding` keeps the rows
/// carrying one, and no issue appears among them.
#[test]
fn tripwires_lists_the_decisions_each_entry_guards() {
    let sandbox = Sandbox::new("tripwires", "minimal");
    sandbox.write("docs/tripwires.md", ONE_TRIPWIRE);

    let (all, stderr, code) = sandbox.run(&["tripwires"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(
        all.lines()
            .next()
            .map(|l| l.split_whitespace().collect::<Vec<_>>()),
        Some(vec!["anchor", "id", "title", "guarding"]),
        "{all}"
    );
    let row = all.lines().nth(1).expect("one tripwire");
    // The title loses the slug that defines the entry, and the guarded decision is a column.
    assert!(row.contains("a-fixture-tripwire"), "{row}");
    assert!(row.contains("Guarding the fixture's own decision"), "{row}");
    assert!(!row.contains("##a-fixture-tripwire"), "{row}");
    assert!(
        row.trim_end().ends_with("design@minimal@mock-anchor"),
        "{row}"
    );
    assert!(!all.contains("The mock has one issue"), "{all}");

    let (kept, _, code) = sandbox.run(&["tripwires", "--guarding", "design@minimal@mock-anchor"]);
    assert_eq!(code, 0, "{kept}");
    assert_eq!(kept.lines().count(), 2, "{kept}");

    let (dropped, _, code) =
        sandbox.run(&["tripwires", "--guarding", "design@minimal@mock-anchor-2"]);
    assert_eq!(code, 1, "{dropped}");
    assert!(dropped.contains("(no entry)"), "{dropped}");
}

/// The claim: `show` prints a file entry whole and a heading entry's section, lists every inbound
/// reference as `file:line`, exits 1 on a reference that resolves to nothing and 2 on an argument
/// that is not reference-shaped.
#[test]
fn show_prints_the_entry_and_what_points_at_it() {
    let sandbox = Sandbox::new("show", "minimal");
    sandbox.write("docs/open-issues/the-second-thing.md", SECOND_ISSUE);
    sandbox.write("docs/tripwires.md", ONE_TRIPWIRE);

    // A file entry: the file whole, frontmatter included.
    let (entry, stderr, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(entry.contains("kind: todo"), "{entry}");
    assert!(entry.contains("## Summary"), "{entry}");
    assert!(
        entry.contains("docs/open-issues/the-second-thing.md:1"),
        "{entry}"
    );

    // A heading entry: that heading's section and not the whole file.
    let (heading, _, code) = sandbox.run(&["show", "tripwire@minimal@a-fixture-tripwire"]);
    assert_eq!(code, 0, "{heading}");
    assert!(heading.contains("**Fires when:**"), "{heading}");
    assert!(
        !heading.contains("# Tripwires\n"),
        "the level-one head is another section: {heading}"
    );

    // The inbound half: the entry above names a decision, and that decision's `show` finds it.
    let (inbound, _, code) = sandbox.run(&["show", "design@minimal@mock-anchor"]);
    assert_eq!(code, 0, "{inbound}");
    assert!(inbound.contains("referenced at:"), "{inbound}");
    assert!(inbound.contains("docs/tripwires.md:"), "{inbound}");

    // An entry nothing points at says so, rather than printing an empty list.
    let (alone, _, code) = sandbox.run(&["show", "issue@minimal@the-second-thing"]);
    assert_eq!(code, 0, "{alone}");
    assert!(alone.contains("referenced by nothing"), "{alone}");

    // The two failures are different questions and different codes.
    let (gone, _, code) = sandbox.run(&["show", "issue@minimal@no-such-entry"]);
    assert_eq!(code, 1, "{gone}");
    assert!(gone.contains("resolves to nothing"), "{gone}");
    for shape in ["not-a-reference", "design@minimal", "design@minimal@a@b"] {
        let (_, err, code) = sandbox.run(&["show", shape]);
        assert_eq!(code, 2, "{shape}: {err}");
    }
}

/// The claim, per `design@model@register-home-reference`: `show` on a `register` reference prints
/// the home the tree holds, a file for a heading home in one file and a directory for one split
/// into a directory, with the register's shape, then every site that cites it; one the check
/// refuses resolves to nothing with the check's finding, its statement then its repair. Mutations
/// checked, and caught: the `listed(&file)` branch disabled; the two texts of the cause swapped in
/// the register arm of `show`.
#[test]
fn show_of_a_register_reference_prints_the_home_the_tree_holds() {
    let sandbox = Sandbox::new("show-register", "dirhome");
    sandbox.write(
        "docs/rejected.md",
        "# Rejected alternatives\n\nNone yet; the tripwires sit in `register@dirhome@tripwire`.\n\n\
         Every component's sit in `register@*@tripwire`.\n",
    );

    let (file, stderr, code) = sandbox.run(&["show", "register@dirhome@tripwire"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(file.contains("dirhome: docs/tripwires.md"), "{file}");
    assert!(file.contains("Heading"), "{file}");
    assert!(file.contains("docs/rejected.md:3"), "{file}");
    // A citation through `*` names this component's home too.
    assert!(file.contains("docs/rejected.md:5"), "{file}");
    // One line per home of the anchor named, and under `*` one per component: never a
    // location's or a plan anchor's.
    assert!(!file.contains("plans:"), "{file}");
    let (every, stderr, code) = sandbox.run(&["show", "register@*@design"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(every.contains("dirhome: docs/design/"), "{every}");
    assert!(!every.contains("plans:"), "{every}");

    let (dir, stderr, code) = sandbox.run(&["show", "register@dirhome@design"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(dir.contains("dirhome: docs/design/"), "{dir}");
    assert!(dir.contains("referenced by nothing"), "{dir}");

    let (refused, _, code) = sandbox.run(&["show", "register@dirhome@spec"]);
    assert_eq!(code, 1, "{refused}");
    assert!(refused.contains("resolves to nothing"), "{refused}");
    assert!(refused.contains("carries no spec register"), "{refused}");
    // The statement follows "resolves to nothing:", and the repair follows the arrow.
    assert!(
        refused.contains("resolves to nothing: `register@dirhome@spec` names"),
        "{refused}"
    );
    assert!(
        refused.contains("→ the anchors that carry one:"),
        "{refused}"
    );
}

/// The claim, per `design@model@register-home-reference`: `show` prints only a home the tree
/// holds in one of its two shapes, as `anchors` and `check` read it, so a file at the path of a
/// heading home's directory, and a directory at the path of its file, hold neither shape.
/// Mutations checked, in `show` of `path@query@src/show.rs`: `.any(|l| l == p)` of `listed` made
/// `.any(|l| l == p || l.starts_with(p))`, which prints `docs/tripwires.md` for the directory
/// planted there; and `l.starts_with(p) && l != p` of `holds_dir` made `l.starts_with(p)`, which
/// prints `docs/tripwires/` for the file planted there; each caught.
#[test]
fn show_of_a_register_reference_takes_no_path_of_the_other_shape_for_the_home() {
    let sandbox = Sandbox::new("show-register-other-shape", "dirhome");
    std::fs::remove_file(sandbox.path("docs/tripwires.md")).expect("the tripwire home is there");
    sandbox.write("docs/tripwires", "not the tripwire home\n");
    sandbox.write(
        "docs/tripwires.md/inside.txt",
        "not the tripwire home either\n",
    );
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["show", "register@dirhome@tripwire"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("dirhome: (the tree holds neither shape)"),
        "{out}"
    );
}

/// The claim, per `design@model@planned-path-form`: `show` on a planned reference resolves whether
/// or not the target exists, says which, and lists the plans that cite it, which are the sites a
/// conversion edits; one the check refuses resolves to nothing with the check's finding, its
/// statement then its repair. Mutation checked, and caught: the two texts of the cause swapped in
/// the planned arm of `show`.
#[test]
fn show_of_a_planned_path_lists_its_citations_and_says_whether_it_exists() {
    let sandbox = Sandbox::new("show-planned", "minimal");
    sandbox.write(
        "docs/plans/README.md",
        "# Plan documents\n\nThe mock's plans directory: specs under specs/, milestones under \
         milestones/.\n\nIt creates `planned@minimal@code/new.rs` beside \
         `planned@minimal@code/lib.rs`.\n\nThe same target, slashed: `planned@minimal@code/new.rs/`.\n",
    );
    let (absent, stderr, code) = sandbox.run(&["show", "planned@minimal@code/new.rs"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(absent.contains("does not hold the target"), "{absent}");
    assert!(absent.contains("docs/plans/README.md:5"), "{absent}");
    // The slash is a kind claim, not another target: both citations are listed.
    assert!(absent.contains("docs/plans/README.md:7"), "{absent}");

    // The path the planned form converts to lists the planned citations: the sites to edit.
    let (path, _, code) = sandbox.run(&["show", "path@minimal@code/lib.rs"]);
    assert_eq!(code, 0, "{path}");
    assert!(
        path.starts_with("path@minimal@code/lib.rs  code/lib.rs\n"),
        "{path}"
    );
    assert!(path.contains("docs/plans/README.md:5"), "{path}");

    // A reference the check refuses resolves to nothing here too.
    let (refused, _, code) = sandbox.run(&["show", "planned@minimal@../x.rs"]);
    assert_eq!(code, 1, "{refused}");
    assert!(
        refused.contains("resolves to nothing: `planned@minimal@../x.rs` is refused"),
        "{refused}"
    );
    assert!(refused.contains("→ anchor at the anchor"), "{refused}");

    let (present, stderr, code) = sandbox.run(&["show", "planned@minimal@code/lib.rs"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(present.contains("now exists"), "{present}");
    assert!(
        !present.contains("A doc comment pointing"),
        "no body is printed: {present}"
    );
    assert!(present.contains("docs/plans/README.md:5"), "{present}");
}

/// The claim: a tracked document a `.gitignore` line covers is still walked, and the pair is a
/// finding naming the file.
///
/// The recipe is the one the tracker entry this closed carried, and the entry is gone with the
/// defect. Under the hand-rolled matcher the second run printed nothing:
/// the ignore line pruned the document from the walk AND from the inverse assertion, so the
/// dangling reference in it was read by no check and the run exited 0. Git's tracked listing is
/// unaffected by the ignore rules, so the reference is still found, and the contradiction
/// between the index and the ignore rules is reported instead of being silent.
#[test]
fn a_tracked_document_an_ignore_line_covers_is_walked_and_reported() {
    let sandbox = Sandbox::new("tracked-ignored", "minimal");
    sandbox.write("notes/b.md", DANGLING);
    sandbox.stage();

    let (before, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(
        code, 1,
        "the dangling reference is a finding: {before}{stderr}"
    );
    assert!(before.contains("no-such-thing"), "{before}");

    // The recipe: one root gitignore line holding the document's bare filename. The document
    // is already tracked, so `git add -A` leaves it tracked.
    sandbox.write(".gitignore", "b.md\n");
    sandbox.stage();
    let (after, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{after}{stderr}");
    // The contradiction is a phase-2 fact, so the run stops there and the dangling reference
    // is not judged; that the document is still walked is what the walk count says.
    assert_eq!(
        walked_count(&after),
        walked_count(&before),
        "the document must still be walked: {after}"
    );
    assert!(after.contains("phase 2:"), "{after}");
    assert!(
        !after.contains("no-such-thing"),
        "nothing later is judged over an incomplete model: {after}"
    );
    assert!(
        after.contains("notes/b.md") && after.contains("git tracks this file"),
        "the tracked-and-ignored pair must be named: {after}"
    );
    // The summary says how much was walked, on a failing run as readily as a passing one.
    assert!(walked_count(&after) > 0, "{after}");
}

/// The claim: a file outside the walk that cannot be read stops the run at phase 2, naming it.
///
/// The read is made to fail by a loop, not by a mode: the tracked file is replaced on disk by a
/// symlink to itself, which every user fails to open, root included, where root reads through a
/// mode of 000. The index still records a regular file, so the listing does not report a
/// symlink and the file reaches the read.
#[test]
fn an_unreadable_file_outside_the_walk_is_a_phase_two_finding_naming_it() {
    let sandbox = Sandbox::seeded("unreadable-outside", "minimal", &[("notes/old.txt", "x\n")]);
    let path = sandbox.path("notes/old.txt");
    std::fs::remove_file(&path).expect("the file");
    link_file("old.txt", &path);
    assert!(
        std::fs::read(&path).is_err(),
        "the loop must fail every read, or this test asserts nothing"
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(out.contains("phase 2:"), "{out}");
    let about: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("notes/old.txt"))
        .collect();
    assert_eq!(about.len(), 1, "{out}");
    assert!(about[0].contains("could not be read"), "{out}");

    // Readable again, it is an ordinary file outside the walk, and the run passes.
    std::fs::remove_file(&path).expect("the symlink");
    std::fs::write(&path, "x\n").expect("the file");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
}

/// The claim: a file outside the walk that git lists and the disk does not hold, and an untracked
/// nested repository, are each a phase-2 finding with a statement of its own, not the one for a
/// file that could not be read.
#[test]
fn a_missing_file_and_a_nested_repository_outside_the_walk_are_named_for_what_they_are() {
    let sandbox = Sandbox::seeded("missing-outside", "minimal", &[("notes/old.txt", "x\n")]);
    std::fs::remove_file(sandbox.path("notes/old.txt")).expect("the file");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let about: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("notes/old.txt"))
        .collect();
    assert_eq!(about.len(), 1, "{out}");
    assert!(
        about[0].contains("the working tree does not hold it"),
        "{out}"
    );
    assert!(out.contains("stage the deletion"), "{out}");

    let nested = Sandbox::new("nested-outside", "minimal");
    nested.write("sub/a.txt", "x\n");
    git(&nested.path("sub"), &["init", "-q"]);
    let (out, stderr, code) = nested.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let about: Vec<&str> = out.lines().filter(|l| l.starts_with("sub")).collect();
    assert_eq!(about.len(), 1, "{out}");
    assert!(
        about[0].contains("a repository nested in this one"),
        "{out}"
    );
}

/// The claim: a name the walk refuses is printed as git lists it, by `check --staged` and by the label
/// of `commits`, a link's as a file's, and is reported beside a file whose path differs from it by the
/// separator alone. The index and the commit hold the names, so every system runs it, though Windows
/// alone can take one for the other. Mutations, each caught: the label of `commits` respelling `\`;
/// and, on Windows alone, the links printed by `Finding::in_file`, the covered set asked before the
/// refusal.
#[test]
fn a_refused_name_of_an_index_or_a_commit_is_printed_as_listed() {
    let history = History::new("refused-listed");
    tiny_project(&history, false);
    history.write("notes/b.md", "# B\n\nA note.\n");
    let base = history.commit("The project is created\n");
    // Git for Windows refuses such a name otherwise.
    history.git(&["config", "core.protectNTFS", "false"]);
    let blob = {
        let out = Command::new("git")
            .args(["rev-parse", "HEAD:notes/b.md"])
            .current_dir(&history.dir)
            .output()
            .expect("git runs");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    for entry in [
        format!("100644,{blob},notes\\b.md"),
        format!("120000,{blob},notes\\link.md"),
    ] {
        history.git(&["update-index", "--add", "--cacheinfo", &entry]);
    }
    let named = |out: &str, prefix: &str, name: &str, what: &str| {
        let line = format!("{prefix}notes\\{name}  ");
        assert!(
            out.lines()
                .any(|l| l.starts_with(&line) && l.contains(what)),
            "no `{line}` with `{what}` in {out}"
        );
        assert!(!out.contains(&format!("{prefix}notes/{name}")), "{out}");
    };
    let (out, stderr, code) = history.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{out}{stderr}");
    named(&out, "", "b.md", "Windows forbids in a name");
    named(&out, "", "link.md", "is a symlink");
    history.git(&["commit", "-q", "-m", "The names are committed"]);
    let (out, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{out}{stderr}");
    let sha = out
        .lines()
        .find_map(|l| l.strip_prefix("commit ")?.split(':').next())
        .expect("a finding of a commit")
        .to_string();
    let prefix = format!("commit {sha}: ");
    named(&out, &prefix, "b.md", "Windows forbids in a name");
    named(&out, &prefix, "link.md", "is a symlink");
}

/// The claim: an untracked file whose name is not UTF-8 and that is no text is named in the note on
/// untracked files, which asks git's listing for the finding's file by the bytes the name has. Windows
/// and macOS refuse the name, per `design@knowledge-architect@platform-skips`. Mutation:
/// `spelled` of `path@model@src/finding.rs` giving the text of `slashed` on every system; caught.
#[cfg(target_os = "linux")]
#[test]
fn an_untracked_file_whose_name_is_not_utf_eight_is_named_as_untracked() {
    use std::os::unix::ffi::OsStrExt;
    let sandbox = Sandbox::new("untracked-bytes", "minimal");
    sandbox.stage();
    let name = std::ffi::OsStr::from_bytes(b"notes/b\xff.md");
    std::fs::write(sandbox.path("").join(name), b"\xff\xfe").expect("the file");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(out.contains("1 file above is untracked: notes/b"), "{out}");
}

/// The claim: a symlink whose name the walk refuses is one finding, the link's, and not a second
/// for its name. Windows refuses the name, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_symlink_with_a_refused_name_is_one_finding() {
    let sandbox = Sandbox::new("symlink-refused", "minimal");
    link_file("README.md", sandbox.path("a:b"));
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let about: Vec<&str> = out.lines().filter(|l| l.starts_with("a:b")).collect();
    assert_eq!(about.len(), 1, "{out}");
    assert!(about[0].contains("symlink"), "{out}");
}

/// The claim: a tree holding `check`'s own crate at another path than the binary was built
/// from is a second checkout of the tool, and no command runs over it: the binary would judge it
/// with the other checkout's code.
///
/// The copy stands for the second checkout: a crate declaring `check`'s package name at the
/// path relative to the tree `check` has in this repository. The reverse arrangement, two
/// checkouts building into one target directory, is what produces this state in practice.
#[test]
fn a_tree_holding_the_tool_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-build",
        "minimal",
        &[(
            "crates/cli/Cargo.toml",
            "[package]\nname = \"knowledge-architect\"\n",
        )],
    );
    for command in [&["check"][..], &["issues"][..]] {
        let (out, stderr, code) = sandbox.run(command);
        assert_eq!(code, 2, "{command:?}: {out}{stderr}");
        assert!(stderr.contains("built from another checkout"), "{stderr}");
        assert!(
            // The profile of the clean is the binary's, which is this test's.
            stderr.contains(&format!(
                "cargo clean{} -p knowledge-architect -p knowledge-architect-check -p knowledge-architect-git -p knowledge-architect-cargo-reader -p knowledge-architect-model -p knowledge-architect-create -p knowledge-architect-query -p knowledge-architect-transcript -p knowledge-architect-agent-skills`",
                if cfg!(debug_assertions) {
                    ""
                } else {
                    " --release"
                }
            )),
            "{stderr}"
        );
        assert!(out.is_empty(), "nothing ran: {out}");
    }
}

/// The claim: the refusal covers every library the binary links, the git crate's included, so a
/// tree holding the git crate at another path than the binary was built from is refused too.
#[test]
fn a_tree_holding_the_git_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-git",
        "minimal",
        &[(
            "crates/git/Cargo.toml",
            "[package]\nname = \"knowledge-architect-git\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-git` was compiled at"),
        "{stderr}"
    );
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The claim: the refusal covers each crate that holds a command's logic, so a tree holding one at
/// another path than the binary was built from is refused.
#[test]
fn a_tree_holding_a_command_s_crate_at_another_path_than_the_binarys_is_refused() {
    for name in ["create", "query", "transcript"] {
        let package = format!("knowledge-architect-{name}");
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("crates/{name}/Cargo.toml");
        let sandbox = Sandbox::seeded(
            &format!("foreign-{name}"),
            "minimal",
            &[(path.as_str(), manifest.as_str())],
        );
        let (out, stderr, code) = sandbox.run(&["check"]);
        assert_eq!(code, 2, "{name}: {out}{stderr}");
        assert!(
            stderr.contains(&format!("its `{package}` was compiled at")),
            "{stderr}"
        );
        assert!(out.is_empty(), "nothing ran: {out}");
    }
}

/// The claim: the refusal covers the model crate too, so a tree holding it at another path than the
/// binary was built from is refused.
#[test]
fn a_tree_holding_the_model_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-model",
        "minimal",
        &[(
            "crates/model/Cargo.toml",
            "[package]\nname = \"knowledge-architect-model\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-model` was compiled at"),
        "{stderr}"
    );
    assert!(out.is_empty(), "nothing ran: {out}");
}

/// The claim: a name holding a line break is one finding, on one line, and the file is read by
/// nothing; a `skip-files` row keeps it. Windows refuses the name, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
#[test]
fn a_name_holding_a_newline_is_one_finding_on_one_line_and_its_contents_are_read_by_nothing() {
    // The reproduction the issue named: a markdown file whose name holds a newline, holding a
    // reference that would be a finding if the file were read. The refusal is the one finding,
    // on one line, with the newline escaped; the reference inside is reported by nothing.
    let sandbox = Sandbox::seeded("newline-name", "minimal", &[("notes/a\nb.md", DANGLING)]);
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let about: Vec<&str> = out.lines().filter(|l| l.contains("notes/a")).collect();
    assert_eq!(about.len(), 1, "{out}");
    assert!(
        about[0].starts_with("notes/a\\nb.md  ") && about[0].contains("holds a line break"),
        "{out}"
    );
    assert!(!out.contains("no-such-thing"), "read by nothing: {out}");

    // The declared way to keep such a file: a `skip-files` row, which a TOML string spells
    // with an escape. The row takes the file out of the walk like any other, so the run
    // passes and the file is still read by nothing.
    let kept = Sandbox::seeded("newline-kept", "minimal", &[("notes/a\nb.md", DANGLING)]);
    let manifest =
        std::fs::read_to_string(kept.path("knowledge-architect.toml")).expect("the manifest");
    kept.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            "skip-files = [\"notes/a\\nb.md\", \"notes/generated.md\"]",
        ),
    );
    kept.stage();
    let (out, stderr, code) = kept.run(&["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("notes/a"), "{out}");
}

/// The claim: a `.gitignore` below the root decides the walk too.
///
/// The matcher this replaced read the root file alone, so a document under a nested ignore was
/// walked and its planted defect reported. Both halves are asserted, because a test that only
/// showed the silence would pass over a walk that had stopped reading anything at all.
#[test]
fn a_nested_gitignore_is_honoured() {
    let ignored = Sandbox::seeded(
        "nested-ignored",
        "minimal",
        &[
            ("notes/.gitignore", "scratch.md\n"),
            ("notes/scratch.md", DANGLING),
        ],
    );
    let (out, stderr, code) = ignored.run(&["check"]);
    assert!(
        !out.contains("no-such-thing"),
        "the nested ignore rule covers it: {out}{stderr}"
    );
    assert_eq!(code, 0, "{out}{stderr}");

    let walked = Sandbox::seeded(
        "nested-walked",
        "minimal",
        &[("notes/scratch.md", DANGLING)],
    );
    let (walked_out, stderr, code) = walked.run(&["check"]);
    assert_eq!(
        code, 1,
        "without the rule the file is live: {walked_out}{stderr}"
    );
    assert!(walked_out.contains("no-such-thing"), "{walked_out}");
    // Exactly one file separates the two copies, and the count says so. A count that did not
    // follow the walk would read alike here.
    assert_eq!(walked_count(&walked_out), walked_count(&out) + 1);
}

/// The claim: no `git` on the path is exit 2 naming git, never an empty walk.
///
/// An empty walk is the dangerous answer: a project with no document is reported as one with
/// nothing wrong, which is the failure class this tool exists to prevent.
#[test]
fn a_run_with_no_git_on_the_path_is_exit_two_naming_git() {
    let sandbox = project("minimal");
    let empty = sandbox.outside("empty");
    std::fs::create_dir_all(&empty).expect("a directory holding no git");
    let (stdout, stderr, code) = run_with_path(&sandbox.dir, &["check"], &empty);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("git is not on the PATH"), "{stderr}");
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// The claim: a project directory outside any git worktree is exit 2 carrying git's own reason.
#[test]
fn a_project_outside_a_worktree_is_exit_two_carrying_gits_reason() {
    let sandbox = Sandbox::without_git("no-worktree", "minimal");
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.to_lowercase().contains("not a git repository"),
        "{stderr}"
    );
    assert!(!stdout.contains("PASSED"), "{stdout}");
}

/// The claim: a path reference whose target the ignore rules cover is exempt from the existence
/// assertion, and the exemption is decided by the rules rather than by what is on disk.
///
/// The target below is on no disk at all: it is a generated path, which is the case the
/// exemption exists for. A run that asked the filesystem, or that asked git nothing, reports it
/// as dangling — so the second half of the test is the same tree without the ignore line.
#[test]
fn a_reference_to_an_ignored_target_is_exempt_and_the_rules_decide_it() {
    let pointer = "# A mock document\n\nIt points at `path@minimal@build-output/out.txt` and at \
                   `path@minimal@build-output/`.\n";
    let exempt = Sandbox::seeded(
        "ignored-target",
        "minimal",
        &[(".gitignore", "build-output/\n"), ("notes/a.md", pointer)],
    );
    let (out, stderr, code) = exempt.run(&["check"]);
    assert_eq!(code, 0, "the ignore rules cover the target: {out}{stderr}");
    assert!(!out.contains("build-output"), "{out}");

    let asserted = Sandbox::seeded("unignored-target", "minimal", &[("notes/a.md", pointer)]);
    let (out, stderr, code) = asserted.run(&["check"]);
    assert_eq!(
        code, 1,
        "without the rule the target is asserted: {out}{stderr}"
    );
    assert_eq!(
        out.lines().filter(|l| l.contains("does not exist")).count(),
        2,
        "both the file claim and the directory claim: {out}"
    );
}

/// The claim: a tracked file the working tree does not hold is reported, not dropped.
///
/// An unstaged deletion leaves a path in git's listing with no bytes behind it. Dropping it
/// would take a live document out of every check on the strength of a working-tree state, which
/// is the shape `design@model@a-failed-parse-is-loud` refuses. The finding names the deletion
/// rather than reporting an encoding failure, because the two need different repairs.
#[test]
fn a_tracked_file_the_working_tree_does_not_hold_is_reported() {
    let sandbox = Sandbox::new("deleted-tracked", "minimal");
    let (before, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(
        code, 0,
        "the fixture starts clean under this family: {before}{stderr}"
    );

    std::fs::remove_file(sandbox.path("notes/b.md")).expect("a staged fixture file");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.contains("notes/b.md") && out.contains("the working tree does not hold it"),
        "{out}"
    );
    assert_eq!(
        walked_count(&out),
        walked_count(&before),
        "the path stays in the walk while the index holds it"
    );

    // Staging the deletion is the repair, and it takes the path out of the listing. What is
    // then reported is the fixture's own pointer at the file, dangling, which is the tree's
    // fact and not the walk's.
    sandbox.stage();
    let (after, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{after}{stderr}");
    assert!(
        !after.contains("the working tree does not hold it"),
        "{after}"
    );
    assert!(
        after.contains("`path@notes@b.md` does not exist"),
        "{after}"
    );
    assert_eq!(walked_count(&after), walked_count(&before) - 1);
}

/// The claim: the developer's own global ignore file does not decide what is walked.
///
/// `core.excludesFile` lives in the home directory and is no part of any project, so a line in
/// it would take an untracked live document out of every check on one clone and not on another.
/// The run is pinned against it, and this states the pin by giving the run a home directory
/// whose git configuration ignores one of the fixture's files.
#[test]
fn a_per_user_ignore_file_does_not_decide_the_walk() {
    // The document is left UNTRACKED on purpose: the ignore rules act on untracked files
    // alone, so a staged one would be listed whatever any ignore file said and the test would
    // pass over the pin without touching it.
    let sandbox = Sandbox::new("global-ignore", "minimal");
    sandbox.write("notes/scratch.md", DANGLING);
    let home = sandbox.outside("home");
    std::fs::create_dir_all(home.join(".config/git")).expect("a fake home");
    std::fs::write(home.join(".config/git/ignore"), "scratch.md\n").expect("a global rule");
    std::fs::write(
        home.join(".gitconfig"),
        "[core]\n\texcludesFile = ~/.config/git/ignore\n",
    )
    .expect("a global configuration");

    let config = home.join(".config");
    let env: Vec<(&str, &Path)> = vec![("HOME", home.as_path()), ("XDG_CONFIG_HOME", &config)];
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &env);
    assert_eq!(code, 1, "the document stays live: {out}{stderr}");
    assert!(out.contains("no-such-thing"), "{out}");

    // The same run without the fake home, so the count is the same either way.
    let (plain, _, _) = sandbox.run(&["check"]);
    assert_eq!(walked_count(&out), walked_count(&plain));
}

/// The claim: a project written this way has nothing wrong with it, so a commit over it is
/// judged and contributes no finding of its tree.
///
/// Every test below reads a planted finding out of a run whose other findings are none. With
/// a tree that failed, every commit would carry its tree's findings and each test's counts
/// would be counts of the fixture.
#[test]
fn the_fixture_project_is_one_the_checks_find_nothing_wrong_with() {
    let history = History::new("commit-clean");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

/// The claim: where two or more commits of the range fail on one generated file, `commits` prints
/// one line naming the file and the repair that reaches every one of them, regenerating it at
/// each and folding each regeneration into its commit, since `index` at the tip repairs the last
/// alone; a file one commit fails on gets no such line. Per `design@check@finding-names-the-repair`,
/// the line names no cause.
#[test]
fn commits_names_the_repair_of_a_generated_file_several_commits_fail_on() {
    let history = History::new("commits-generated");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // Committed by hand, so no index is regenerated: every commit holds the stale listing.
    let raw = |subject: &str| {
        history.git(&["-c", "core.excludesFile=/dev/null", "add", "-A"]);
        history.git(&["commit", "-q", "-m", subject]);
    };
    let index = "docs/open-issues/index.md";
    let listing = std::fs::read_to_string(history.dir.join(index)).expect("the index");
    history.write(
        index,
        &format!("{listing}| todo | A row no entry backs |\n"),
    );
    raw("The index gains a row");
    history.write("notes.txt", "one\n");
    raw("A note");
    history.write("notes.txt", "two\n");
    raw("The note again");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let line = stdout
        .lines()
        .find(|l| l.contains(index) && l.contains("3 commits"))
        .unwrap_or_else(|| panic!("a line naming the file and its commits: {stdout}"));
    assert!(line.contains("fold"), "{line}");
    let (stdout, stderr, code) = history.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!stdout.contains("fold"), "one failing commit: {stdout}");

    // Two commits failing on a hand-written file get no such line: `index` is no repair there.
    history.write(index, &listing);
    let fixed = history.commit("The index is regenerated\n");
    let readme = std::fs::read_to_string(history.dir.join("README.md")).expect("the README");
    history.write(
        "README.md",
        &format!("{readme}\nIt leans on `design@tiny@no-such-decision`.\n"),
    );
    raw("The README leans on nothing");
    history.write("notes.txt", "three\n");
    raw("The note a third time");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{fixed}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!stdout.contains("fold"), "a hand-written file: {stdout}");
}

#[test]
fn a_message_naming_nothing_that_exists_fails_and_names_the_commit_and_the_line() {
    let history = History::new("commit-dangling");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit(
        "A subject line\n\nA body naming `design@tiny@no-such-decision`, which is nowhere.\n",
    );
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{sha} failed: its message carries 1 finding(s)")),
        "{stdout}"
    );
    // The commit, then the line inside the message: the body sits on line three.
    assert!(
        stdout.contains(&format!("commit {sha}:3")),
        "the finding names the commit and the line: {stdout}"
    );
    assert!(stdout.contains("no-such-decision"), "{stdout}");
}

/// `tiny_project`, with `[commits] refuse-branch-shas = true` in its manifest.
fn tiny_project_refusing_branch_shas(history: &History) {
    tiny_project(history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        format!("{text}\n[commits]\nrefuse-branch-shas = true\n"),
    )
    .expect("the manifest is rewritten");
}

/// The claim: under `refuse-branch-shas`, a message citing a commit of the range by its SHA
/// fails, naming the commit and the line, and the citing commit is counted as failed, its line
/// naming the citations and how many; the repair names the subject, and how a SHA outside the
/// range that shares the digits is written. Mutations checked: the count off by one; the repair's
/// "write enough of its digits that no commit" made "cite it freely that no commit".
#[test]
fn a_message_citing_a_commit_of_the_range_by_sha_fails_under_refuse_branch_shas() {
    let history = History::new("commit-branch-sha");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let second = history.commit(&format!(
        "A second change\n\nIt follows {first}.\nIt names {first} again.\n"
    ));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("commit {second}:3")), "{stdout}");
    assert!(stdout.contains(&format!("commit {second}:4")), "{stdout}");
    // The cited commit is named by its 7-digit abbreviation, followed by the rest of the sentence.
    assert!(
        stdout.contains(&format!(
            "`{first}` cites commit {first}, a commit of the range"
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!(
            "{second} failed: it cites the range by SHA 2 time(s)\n"
        )),
        "{stdout}"
    );
    assert!(stdout.contains(&format!("{first} passed")), "{stdout}");
    assert!(
        stdout.contains(
            "→ name that commit by its subject; where the word cites a commit outside the range \
             whose first digits are the same, write enough of its digits that no commit of the \
             range starts with them\n"
        ),
        "the repair of a SHA outside the range that shares the digits is named: {stdout}"
    );
}

/// The claim: whether a commit is judged for branch SHAs is read from that commit's own
/// manifest, not from the working tree's. Mutation: reading the working tree's manifest, which
/// the last commit turns the option off in, lets the citing commit pass.
#[test]
fn a_commit_is_judged_for_branch_shas_under_its_own_manifest() {
    let history = History::new("commit-branch-sha-own-manifest");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("refuse-branch-shas = true", "refuse-branch-shas = false"),
    )
    .expect("the manifest is rewritten");
    let third = history.commit("The option is turned off\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("{second} failed")), "{stdout}");
    assert!(stdout.contains(&format!("{third} passed")), "{stdout}");
}

/// The claim: a commit whose tree carries a finding of its own is still judged for branch SHAs,
/// and both are reported. Mutation: judging citations only where the tree is clean drops them.
#[test]
fn a_citation_in_a_commit_whose_tree_fails_is_reported_beside_the_tree_finding() {
    let history = History::new("commit-branch-sha-failing-tree");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "README.md",
        "# tiny\n\nA project a test builds. It names `design@tiny@no-such-decision`.\n",
    );
    let second = history.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("no-such-decision"), "{stdout}");
    assert!(stdout.contains(&format!("commit {second}:3")), "{stdout}");
}

/// The claim: a commit whose tree stops at phase 2 is still scanned for citations of the range,
/// and its line names both causes with the count, per `design@check@branch-shas-are-refused`;
/// without the option, the same commit is not scanned.
#[test]
fn a_citation_in_a_commit_whose_tree_stops_at_phase_two_is_reported() {
    let history = History::new("commit-branch-sha-stopped-tree");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    let second = history.commit(&format!(
        "A second change\n\nIt follows {first}.\nIt names {first} again.\n"
    ));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("commit {second}:3")), "{stdout}");
    assert!(stdout.contains(&format!("commit {second}:4")), "{stdout}");
    assert!(
        stdout.contains(&format!(
            "{second} failed: its tree stops at phase 2 with 1 finding(s); its message was \
             judged against nothing; it cites the range by SHA 2 time(s)\n"
        )),
        "{stdout}"
    );

    let plain = History::new("commit-branch-sha-stopped-tree-off");
    tiny_project(&plain, false);
    let base = plain.commit("The project is created\n");
    let first = plain.commit("A first change\n");
    plain.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    plain.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let (stdout, stderr, code) = plain.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("its tree stops at phase 2"), "{stdout}");
    assert!(!stdout.contains("cites the range"), "{stdout}");
}

/// The claim: a commit whose tree stops at phase 1 is not scanned for citations, since its
/// manifest did not resolve, per `design@check@branch-shas-are-refused`.
#[test]
fn a_commit_whose_tree_stops_at_phase_one_is_not_scanned_for_citations() {
    let history = History::new("commit-branch-sha-phase-one");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("manifest");
    history.write("knowledge-architect.toml", &format!("{manifest}\n[lint]\n"));
    let second = history.commit(&format!(
        "A table no extension claims\n\nIt follows {first}.\n"
    ));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{second} failed: its tree stops at phase 1")),
        "{stdout}"
    );
    assert!(!stdout.contains("cites the range"), "{stdout}");
    assert!(!stdout.contains(&format!("commit {second}:3")), "{stdout}");
}

/// The claim: a Rust document is read whole, its code included. Mutation: reading Markdown
/// documents alone misses it.
#[test]
fn a_rust_document_citing_a_commit_of_the_range_fails() {
    let history = History::new("commit-branch-sha-rust");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "src/lib.rs",
        &format!("const FOLLOWS: &str = \"{first}\";\n"),
    );
    let second = history.commit("A source file names a change\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("commit {second}: src/lib.rs:1")),
        "{stdout}"
    );
}

/// The claim: a document of a commit's tree citing a commit of the range fails too, named by
/// the commit and the file.
#[test]
fn a_document_citing_a_commit_of_the_range_by_sha_fails_under_refuse_branch_shas() {
    let history = History::new("commit-branch-sha-doc");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    let first = history.commit("A first change\n");
    history.write(
        "README.md",
        &format!("# tiny\n\nA project a test builds. It changed in {first}.\n"),
    );
    let second = history.commit("The readme names a change\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("commit {second}: README.md:3")),
        "{stdout}"
    );
}

/// The claim: a SHA outside the range passes under the option, and a citation of the range
/// passes without it. Mutations: matching any hex run fails the first half, and ignoring the
/// manifest fails the second.
#[test]
fn a_sha_outside_the_range_or_a_project_without_the_option_passes() {
    let history = History::new("commit-main-sha");
    tiny_project_refusing_branch_shas(&history);
    let base = history.commit("The project is created\n");
    history.commit(&format!(
        "A change\n\nIt builds on {base}, already on the main branch.\n"
    ));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");

    let plain = History::new("commit-branch-sha-off");
    tiny_project(&plain, false);
    let base = plain.commit("The project is created\n");
    let first = plain.commit("A first change\n");
    plain.commit(&format!("A second change\n\nIt follows {first}.\n"));
    let (stdout, stderr, code) = plain.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

#[test]
fn a_message_naming_the_entry_its_commit_deletes_resolves_against_the_parent() {
    let history = History::new("commit-parent");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.remove("docs/open-issues/a-closable-issue.md");
    let sha = history
        .commit("The closable issue is closed\n\nIt closed `issue@tiny@a-closable-issue`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(
        code, 0,
        "the parent tree still defines it: {stdout}{stderr}"
    );
    assert!(stdout.contains(&format!("{sha} passed")), "{stdout}");
}

/// The claim: `--help` opens with the binary's own description, not with the doc comment the
/// library writes for a binary's author about the command enum.
#[test]
fn help_opens_with_the_binarys_description() {
    let out = Command::new(klarch())
        .arg("--help")
        .output()
        .expect("the binary runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert_eq!(
        stdout.lines().next(),
        Some("What a project's documents hold, and whether it still holds."),
        "{stdout}"
    );
    assert!(!stdout.contains("flattens this enum"), "{stdout}");
}

/// The claim: in a message, an unanchored path whose first segment only the parent tree holds
/// is still a finding, since the message points at what its commit deletes; a path-shaped span
/// that names nothing in either tree is silent.
#[test]
fn a_message_naming_the_file_its_commit_deletes_by_a_bare_path_is_a_finding() {
    let history = History::new("commit-bare-path");
    tiny_project(&history, false);
    history.write(
        "scratch/notes.md",
        "# Notes\n\nA file a later commit deletes.\n",
    );
    let base = history.commit("The project is created\n");
    let silent = history.commit("A subject line\n\nIt answers in `application/json`.\n");
    history.remove("scratch/notes.md");
    let sha = history.commit("The notes leave\n\nIt deletes `scratch/notes.md`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("commit {sha}:3"))
            && stdout.contains("`scratch/notes.md` is shaped like a path"),
        "{stdout}"
    );
    assert!(!stdout.contains(&format!("commit {silent}:")), "{stdout}");
}

/// The claim: a message's lints on ids read its first parent's tree too, so a message that names
/// in words the decision its commit deletes is reported, and one that names it in the commit
/// before is reported too, against its own tree. Mutation checked: judging the message's lints
/// against its own tree alone leaves the deleting commit's message silent.
#[test]
fn a_message_naming_in_words_the_entry_its_commit_deletes_is_a_finding() {
    let history = History::new("commit-plain-id");
    tiny_project(&history, false);
    let design = "# tiny — design\n\n### A decision this project records `##tiny-anchor`\n\n\
                  It exists so that a message has something to name.\n";
    history.write(
        "docs/design.md",
        &format!("{design}\n### A decision a later commit removes `##gone-anchor`\n"),
    );
    let base = history.commit("The project is created\n");
    let named = history.commit("A subject line\n\nIt keeps the gone-anchor decision.\n");
    history.write("docs/design.md", design);
    let sha = history.commit("The decision leaves\n\nIt removes the gone-anchor decision.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for commit in [named, sha] {
        assert!(
            stdout.contains(&format!("commit {commit}:3"))
                && stdout.contains("`gone-anchor` is written as a plain word"),
            "{stdout}"
        );
    }
}

/// The claim: an id that a commit's tree and its parent's define under different kinds is one
/// finding in its message, listing both references, not one finding per tree. Mutation checked:
/// judging the message's lints on ids once per tree gives two findings on the line.
#[test]
fn a_message_naming_an_id_two_trees_define_apart_lists_both() {
    let history = History::new("commit-id-two-trees");
    tiny_project(&history, false);
    let design = "# tiny — design\n\n### A decision this project records `##tiny-anchor`\n\n\
                  It exists so that a message has something to name.\n";
    history.write(
        "docs/design.md",
        &format!("{design}\n### A second decision `##second-way`\n"),
    );
    let base = history.commit("The project is created\n");
    history.write(
        "docs/design.md",
        &format!("{design}It rejected `rejected@tiny@second-way`.\n"),
    );
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\n### A second decision `##second-way`\n\n`live`. It lost.\n",
    );
    let sha = history.commit("The decision is reversed\n\nThe second-way decision is rejected.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let lines: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with(&format!("commit {sha}:3")))
        .collect();
    assert_eq!(lines.len(), 1, "{stdout}");
    assert!(lines[0].contains("2 entries define it"), "{stdout}");
}

/// The claim: a commit whose message alone carries findings is counted failed, and its line
/// says so, while the commit before it passes. Mutation checked: the message's findings left
/// out of the causes.
#[test]
fn a_commit_failing_on_its_message_alone_is_counted_failed() {
    let history = History::new("commit-message-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let clean = history.commit("A subject line\n\nIt argues from `design@tiny@tiny-anchor`.\n");
    let sha = history
        .commit("A subject line\n\nIt names `design@tiny@nothing` and `design@tiny@none`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("{clean} passed")), "{stdout}");
    assert!(
        stdout.contains(&format!("{sha} failed: its message carries 2 finding(s)")),
        "{stdout}"
    );
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let (stdout, stderr, _) = history.run(&["commits", &format!("{clean}..HEAD")]);
    assert!(
        stdout.contains("1 commit, 0 passed, 1 failed"),
        "{stdout}{stderr}"
    );
}

/// The claim: a lint both trees raise on one line is reported once, and a lint on another line
/// is reported again. Mutation checked: the union of the two trees' lints made a plain extend.
#[test]
fn a_lint_both_trees_raise_is_reported_once() {
    let history = History::new("commit-lint-once");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha =
        history.commit("A subject line\n\nIt reads `docs/design.md`.\nAnd `docs/design.md`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for line in [3, 4] {
        let site = format!("commit {sha}:{line} ");
        assert_eq!(
            stdout.lines().filter(|l| l.contains(&site)).count(),
            1,
            "{stdout}"
        );
    }
}

/// The claim: a message's `path` reference to a target an ignore rule covers is exempt, as the
/// same reference in a document is, though no document of either tree cites it. Mutation checked:
/// the message's own ignore answers left empty reports the target as missing.
#[test]
fn a_message_citing_an_ignored_target_no_document_cites_passes() {
    let history = History::new("commit-message-ignored");
    tiny_project(&history, false);
    // No file is written under `build/`: an ignored target is exempt whether or not it exists,
    // and a file on disk would not tell the two trees' listings from the ignore answer.
    history.write(".gitignore", "build/\n");
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt reads `path@tiny@build/out.txt`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

/// The claim: each tree judges a message's span with the message's own ignore answers, asked
/// against its own anchors: in a commit that renames the project, a span to an ignored path at
/// the old root's name, which only the parent's anchors hold, and one at the new name, which only
/// the commit's own hold, both pass. Mutations checked: the commit's tree, or the parent's, judged
/// with its own answers alone, and the parent's anchors left out of the message's batch, each
/// reports a span.
#[test]
fn a_message_s_ignored_spans_are_judged_in_each_tree_with_its_own_anchors() {
    let history = History::new("commit-message-ignored-rename");
    tiny_project(&history, false);
    history.write(".gitignore", "build/\n");
    let base = history.commit("The project is created\n");
    for rel in ["knowledge-architect.toml", "docs/tripwires.md"] {
        let text = std::fs::read_to_string(history.dir.join(rel)).expect("a file of the project");
        history.write(
            rel,
            &text
                .replace("name = \"tiny\"", "name = \"small\"")
                .replace("design@tiny@", "design@small@"),
        );
    }
    // The old name alone is the case where only the parent's anchors give the question: both
    // names are the root's, so a span at the new name asks git the same path.
    for message in [
        "The project is renamed\n\nIts old build output was `path@tiny@build/out.txt`.\n\
         Its new one is `path@small@build/out.txt`.\n",
        "The project is renamed\n\nIts old build output was `path@tiny@build/out.txt`.\n",
    ] {
        history.commit(message);
        let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
        assert_eq!(code, 0, "{message}: {stdout}{stderr}");
        history.git(&["reset", "-q", "--hard", &base]);
        for rel in ["knowledge-architect.toml", "docs/tripwires.md"] {
            let text =
                std::fs::read_to_string(history.dir.join(rel)).expect("a file of the project");
            history.write(
                rel,
                &text
                    .replace("name = \"tiny\"", "name = \"small\"")
                    .replace("design@tiny@", "design@small@"),
            );
        }
    }
}

/// The claim: a message's span that git refuses to be asked about, one beyond a symbolic link,
/// fails its commit alone, naming git's reason, and the run judges the range rather than stopping.
/// Mutation checked: the refusal propagated with `?` again exits 2 with no commit judged.
#[test]
fn a_message_span_git_refuses_to_ask_about_fails_its_commit_alone() {
    let history = History::new("commit-message-beyond-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt is not `path@tiny@link/design.md`.\n");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
    assert!(
        stdout.contains("failed: git refused the ignore question of its message"),
        "{stdout}"
    );
}

/// The claim: a message's ignore batch that git refuses fails the run, though nothing else is wrong
/// with the commit: the refusal is a finding naming the commit, git's reason and the repair, the
/// verdict counts it and the run exits 1. The commit's tree holds the target as a file under a
/// directory, so the span resolves; the working tree then holds that directory as a symbolic
/// link, which git refuses to be asked through. The repair names the case of a correct span
/// first, since the span is correct here.
#[test]
fn a_refused_message_ignore_batch_fails_a_commit_that_has_nothing_else_wrong() {
    let history = History::new("commit-message-refused-alone");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    let sha = history.commit("A subject line\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
    let finding = stdout
        .lines()
        .position(|l| l.starts_with(&format!("commit {sha}  ")))
        .expect("a finding naming the commit");
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(
        lines[finding].contains("beyond a symbolic link"),
        "{stdout}"
    );
    assert!(lines[finding + 1].contains(CORRECT_SPAN_REPAIR), "{stdout}");
    assert_eq!(
        stdout.trim_end().lines().last(),
        Some("FAILED: 1 finding above"),
        "{stdout}"
    );
}

/// The case of an ignore refusal over a span that its own tree holds, as its repair names it.
const CORRECT_SPAN_REPAIR: &str = "where a tree the span is judged in holds the path git's \
     reason names, the span is correct, and git, which answers about the working tree alone, \
     refuses it because the working tree holds a symbolic link or a submodule in its place";

/// The claim, per `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`: a branch
/// whose later commit replaces a directory by a symbolic link fails `commits` on the earlier
/// commit whose message names a path under that directory, though the span is correct in its own
/// tree and the tip passes `check`; the finding's repair names that case as a correct span, which
/// no reword of the message repairs. Mutation checked: `IGNORE_REPAIR` given its former text,
/// which named a reword of the span for a path beyond a symbolic link, fails the repair's assertion.
#[test]
fn a_span_correct_in_its_commit_and_refused_through_the_tip_s_link_names_no_reword() {
    let history = History::new("commit-message-tip-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    let added = history.commit("A file is added\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("skip-files = []", "skip-files = [\"link\"]"),
    )
    .expect("the manifest is rewritten");
    history.commit("The directory becomes a link\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "the tip passes: {stdout}{stderr}");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    let finding = lines
        .iter()
        .position(|l| l.starts_with(&format!("commit {added}  ")))
        .expect("a finding naming the commit");
    assert!(
        lines[finding].contains("beyond a symbolic link"),
        "{stdout}"
    );
    assert!(lines[finding + 1].contains(CORRECT_SPAN_REPAIR), "{stdout}");
}

/// The claim: a span repeated on one line of a message is one finding per occurrence, whichever
/// tree holds what it names: the commit's own, both, or the parent's alone, as the commit that
/// deletes the file has it. Mutation checked: the union of the two trees' lints made a set again
/// collapses the parent's two occurrences into one.
#[test]
fn a_lint_repeated_on_a_line_is_one_finding_per_occurrence_in_either_tree() {
    let history = History::new("commit-lint-repeated");
    tiny_project(&history, false);
    history.write(
        "scratch/notes.md",
        "# Notes\n\nA file the next commit deletes.\n",
    );
    let base = history.commit("The project is created\n");
    history.remove("scratch/notes.md");
    let sha = history.commit(
        "The notes leave\n\nIt deletes `scratch/notes.md` and `scratch/notes.md`.\n\
         It keeps `docs/design.md` and `docs/design.md`.\n",
    );
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for line in [3, 4] {
        let site = format!("commit {sha}:{line} ");
        assert_eq!(
            stdout.lines().filter(|l| l.contains(&site)).count(),
            2,
            "line {line}: {stdout}"
        );
    }
}

/// The claim: in a message, a backticked `#<id>` is read by no check, whether its id is an entry
/// of the project or names nothing here. Observed failing before the lint was removed: the
/// commit naming `#tiny-anchor` failed the range.
#[test]
fn a_message_holding_a_hash_slug_span_passes() {
    let history = History::new("commit-hash-slug");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt closes `#123` and keeps `#include`.\n");
    history.commit("A subject line\n\nIt argues from `#tiny-anchor`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

/// The claim: in a message, an unanchored path whose first segment only the commit's own tree
/// holds is a finding, as one only the parent holds is.
#[test]
fn a_message_naming_the_file_its_commit_adds_by_a_bare_path_is_a_finding() {
    let history = History::new("commit-bare-added");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("scratch/notes.md", "# Notes\n\nA file this commit adds.\n");
    let sha = history.commit("The notes arrive\n\nIt adds `scratch/notes.md`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("commit {sha}:3"))
            && stdout.contains("`scratch/notes.md` is shaped like a path"),
        "{stdout}"
    );
}

/// The claim: in a message, a bare path is read from the parent's anchors in the parent's tree, so
/// a path relative to a Component the commit removes is still a finding.
#[test]
fn a_message_naming_a_path_of_a_component_its_commit_removes_is_a_finding() {
    let history = History::new("commit-bare-component");
    tiny_project(&history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("components = []", "components = [\"part\"]"),
    )
    .expect("the manifest is rewritten");
    let part = [
        (
            "part/README.md",
            "# part\n\nA Component a later commit removes.\n",
        ),
        ("part/docs/design.md", "# part — design\n\nNo entry.\n"),
        (
            "part/docs/tripwires.md",
            "# Tripwires — part\n\nNo entry.\n",
        ),
        ("part/docs/rejected.md", "# part — rejected\n\nNothing.\n"),
        (
            "part/docs/open-issues/README.md",
            "# Open issues — part\n\nOne file per entry.\n",
        ),
        ("part/src/lib.rs", "pub fn f() {}\n"),
    ];
    for (rel, body) in part {
        history.write(rel, body);
    }
    let base = history.commit("The project is created\n");
    std::fs::write(&manifest, text).expect("the manifest is restored");
    std::fs::remove_dir_all(history.dir.join("part")).expect("the Component is removed");
    let sha = history.commit("The part leaves\n\nIt drops `src/lib.rs`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("commit {sha}:3"))
            && stdout.contains("`src/lib.rs` is shaped like a path"),
        "{stdout}"
    );
}

/// The claim: an unanchored path through a tracked symlink is judged like any other, in a
/// document and in a message, and asks git nothing that a symlink makes it refuse.
#[test]
fn a_bare_path_through_a_tracked_symlink_is_a_finding_and_not_an_error() {
    let history = History::new("bare-symlink");
    tiny_project(&history, false);
    let manifest = history.dir.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest");
    std::fs::write(
        &manifest,
        text.replace("skip-files = []", "skip-files = [\"lnk\"]"),
    )
    .expect("the manifest is rewritten");
    link_dir("docs", history.dir.join("lnk"));
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt reads `lnk/design.md`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("`lnk/design.md` is shaped like a path"),
        "{stdout}"
    );
    history.write("notes.md", "# Notes\n\nSee `lnk/design.md`.\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("`lnk/design.md` is shaped like a path"),
        "{stdout}"
    );
}

/// The claim: a commit message citing a plan document in the commit that deletes it resolves
/// against the parent, for a spec of `specs/` and for a slice spec, and also when the whole
/// milestone leaves, so its anchor is gone from the commit's tree. The deletion that ends a plan
/// document's life is written this way, since a `path` citation of one is refused.
#[test]
fn a_message_naming_the_plan_document_its_commit_deletes_resolves_against_the_parent() {
    let history = History::new("commit-plan-parent");
    tiny_project(&history, false);
    history.write(
        "docs/plans/specs/a-spec/README.md",
        &plan_document(
            "A spec that lands",
            "It is the plan of one pull request.",
            &[],
        ),
    );
    history.write(
        "docs/plans/milestones/a-milestone/README.md",
        &plan_document(
            "A milestone that lands",
            "Its steps: [the first](first-step/README.md), [the last](last-step/README.md); [the index](index.md).",
            &[],
        ),
    );
    history.write(
        "docs/plans/milestones/a-milestone/first-step/README.md",
        &slice_document("Its first step"),
    );
    history.write(
        "docs/plans/milestones/a-milestone/last-step/README.md",
        &slice_document("Its last step"),
    );
    let base = history.commit("The plans are written\n");
    history.remove("docs/plans/specs/a-spec/README.md");
    history.remove("docs/plans/milestones/a-milestone/first-step/README.md");
    history.write(
        "docs/plans/milestones/a-milestone/README.md",
        &plan_document(
            "A milestone that lands",
            "Its step: [the last](last-step/README.md); [the index](index.md).",
            &[],
        ),
    );
    let spec = history.commit(
        "The spec and the first step land\n\nThey leave: `spec@plans@a-spec` and \
         `spec@a-milestone@first-step`.\n",
    );
    for rel in ["README.md", "last-step/README.md", "index.md"] {
        history.remove(&format!("docs/plans/milestones/a-milestone/{rel}"));
    }
    let milestone = history.commit(
        "The milestone lands\n\nIt leaves: `milestone@plans@a-milestone` and \
         `spec@a-milestone@last-step`.\n",
    );
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(
        code, 0,
        "the parent tree still defines each: {stdout}{stderr}"
    );
    assert!(stdout.contains(&format!("{spec} passed")), "{stdout}");
    assert!(stdout.contains(&format!("{milestone} passed")), "{stdout}");
}

/// The claim: a commit message cites a plan document whole, never an item. It is one document
/// at the root, inside no plan, so an item citation in it is the out-of-plan refusal, while the
/// whole document resolves. Mutation checked: `judge_message` resolving with no citing file,
/// which treats the message as inside every plan.
#[test]
fn a_message_cites_a_plan_whole_and_never_an_item() {
    let history = History::new("commit-plan-item");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/plans/specs/a-spec/README.md",
        &plan_document(
            "A spec with one thread",
            "It is the plan of one pull request.",
            &[],
        ),
    );
    history.write(
        "docs/plans/specs/a-spec/deliberation.md",
        "# Its deliberation\n\n## Threads\n\n### It holds one thread `##one-thread`\n\nApproved.\n\n\
         ## Arguments\n\nNone.\n",
    );
    let whole = history.commit("A spec is planned\n\nIt is `spec@plans@a-spec`.\n");
    let item = history.commit("Its thread is named\n\nIt is `thread@a-spec@one-thread`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("{whole} passed")), "{stdout}");
    assert!(
        stdout.contains(&format!("commit {item}:3"))
            && stdout.contains("cites an item of the plan `a-spec` from outside it"),
        "{stdout}"
    );
}

/// The milestone `a-milestone` of a `tiny_project_refusing_branch_shas`, under `history`'s project,
/// with the live slices `names`, each holding its README.md and a deliberation.md. Its README.md
/// links none of them, so a slice moved under `harvested/` leaves no link dangling.
fn milestone_with_slices(history: &History, names: &[&str]) {
    let m = "docs/plans/milestones/a-milestone";
    tiny_project_refusing_branch_shas(history);
    history.write(
        &format!("{m}/README.md"),
        &plan_document("A milestone", "Its slices are its directories.", &[]),
    );
    for name in names {
        history.write(
            &format!("{m}/{name}/README.md"),
            &slice_document("One of its slices"),
        );
        history.write(
            &format!("{m}/{name}/deliberation.md"),
            "# Its deliberation\n\n## Threads\n\nNone.\n\n## Arguments\n\nNone.\n",
        );
    }
}

impl History {
    /// `git mv` of a path of the project to another, the target's parent created first.
    fn mv(&self, from: &str, to: &str) {
        let target = self.dir.join(to);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("the target's parent");
        let from = self.dir.join(from).to_string_lossy().into_owned();
        self.git(&["mv", &from, &target.to_string_lossy()]);
    }
}

/// The claims of the frozen location under `commits`: no change under `harvested/` is a finding of
/// `commits`, since the review before a merge judges whether one is the move that freezes a slice,
/// per `design@check@a-frozen-file-is-guarded-by-the-review`; so the freezing move, a file added beside
/// a frozen slice, an edit of a frozen file and its deletion each pass. And a transcript,
/// `transcripts/1.txt`, never parsed, holding a dangling reference, a slug definition and the SHA
/// of a commit of the range yields no finding, under `refuse-branch-shas`. A regression guard: no code under test
/// remains to mutate for the first claim.
#[test]
fn no_change_under_harvested_is_a_finding_of_commits() {
    let history = History::new("commit-frozen");
    let m = "docs/plans/milestones/a-milestone";
    milestone_with_slices(&history, &["first-step", "last-step"]);
    let base = history.commit("The milestone is planned\n");
    let early = history.commit("An early change of the range\n");
    history.write(
        &format!("{m}/transcripts/1.txt"),
        &format!(
            "A transcript quotes `design@tiny@no-such-entry`, a heading\n\n\
             ### A quoted heading `##a-quoted-slug`\n\nand the commit {early} of the range.\n"
        ),
    );
    let quoted = history.commit("The transcript is committed\n");
    history.write(
        &format!("{m}/README.md"),
        &plan_document(
            "A milestone",
            "Its slices: [the last](last-step/README.md), and one harvested.",
            &[],
        ),
    );
    history.mv(
        &format!("{m}/first-step"),
        &format!("{m}/harvested/first-step"),
    );
    let frozen = history.commit("The first step is harvested\n");
    history.write(
        &format!("{m}/harvested/first-step/notes.md"),
        "# Notes added after the move\n",
    );
    let added = history.commit("A file is added under harvested\n");
    history.write(
        &format!("{m}/harvested/first-step/README.md"),
        &slice_document("Its first step, edited once frozen"),
    );
    let edited = history.commit("A harvested file is edited\n");
    history.remove(&format!("{m}/harvested/first-step/notes.md"));
    let deleted = history.commit("A file under harvested is deleted\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    for sha in [&early, &quoted, &frozen, &added, &edited, &deleted] {
        assert!(stdout.contains(&format!("{sha} passed")), "{sha}: {stdout}");
    }
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

/// The claim: the anchors a message is judged against are its commit's, milestone anchors
/// included, and not the working tree's. The milestone's deletion is staged and not committed
/// before the range is judged, so git's listing of the working tree holds no anchor
/// `a-milestone`, and a run that read the anchors off it would find none in either tree.
#[test]
fn a_commit_s_milestone_anchors_are_read_off_its_own_tree() {
    let history = History::new("commit-milestone-anchor");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/plans/milestones/a-milestone/README.md",
        &plan_document(
            "A milestone",
            "Its step: [the step](a-step/README.md); [the index](index.md).",
            &[],
        ),
    );
    history.write(
        "docs/plans/milestones/a-milestone/a-step/README.md",
        &slice_document("Its step"),
    );
    let sha = history.commit("A milestone is planned\n\nIts step is `spec@a-milestone@a-step`.\n");
    for rel in ["README.md", "a-step/README.md", "index.md"] {
        history.remove(&format!("docs/plans/milestones/a-milestone/{rel}"));
    }
    history.git(&["add", "-A"]);
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(
        code, 0,
        "the commit's own tree defines it: {stdout}{stderr}"
    );
    assert!(stdout.contains(&format!("{sha} passed")), "{stdout}");
}

/// The claim: a reference that resolves in NEITHER tree is reported, however differently the
/// two trees phrase their refusal.
///
/// A commit that adds a component makes the two arms disagree about the words: the parent has
/// no such anchor at all, the commit has the anchor and not the id. Intersecting the findings
/// whole then produces the empty set, and a reference nothing defines anywhere passes.
#[test]
fn a_reference_no_tree_defines_is_reported_though_the_two_refuse_it_differently() {
    let history = History::new("commit-both-refuse");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");

    // A second component, which the parent tree does not know as an anchor at all.
    for (rel, text) in [
        ("other/README.md", "# other\n\nA second component.\n"),
        ("other/CLAUDE.md", "# other\n\nNothing holds of it.\n"),
        (
            "other/docs/design.md",
            "# other — design\n\n### It records one decision `##other-anchor`\n\nIt exists.\n",
        ),
        (
            "other/docs/tripwires.md",
            "# Tripwires — other\n\nNothing yet.\n",
        ),
        (
            "other/docs/rejected.md",
            "# other — rejected designs\n\nNo design rejected yet.\n",
        ),
        (
            "other/docs/open-issues/README.md",
            "# Open issues — other\n\nOne file per entry.\n",
        ),
    ] {
        history.write(rel, text);
    }
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("a manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace("components = []", "components = [\"other\"]"),
    );
    let sha = history.commit(
        "A second component arrives\n\nIt names `design@other@no-such-slug`, which nothing defines.\n",
    );

    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "neither tree defines it: {stdout}{stderr}");
    assert!(stdout.contains(&format!("commit {sha}:3")), "{stdout}");
    assert!(stdout.contains("no-such-slug"), "{stdout}");
}

/// The claim: a commit whose manifest does not load fails the run and is
/// named, and the commit after it is still judged.
///
/// Its message cannot be judged, since no table exists to resolve it against, so the tree's
/// failure is the finding. A run that passed over it would take the message out of the regime
/// with exit 0.
#[test]
fn a_commit_whose_manifest_does_not_load_fails_the_run_and_the_next_one_is_judged() {
    let history = History::new("commit-premigration");
    tiny_project(&history, true);
    let base = history.commit("The project is created\n");
    let old = history.commit("A commit from before the manifest was migrated\n");
    tiny_project(&history, false);
    let new = history.commit("The manifest is migrated\n\nIt records `design@tiny@tiny-anchor`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{old} failed: its tree does not load")),
        "{stdout}"
    );
    assert!(stdout.contains(&format!("{new} passed")), "{stdout}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    assert!(
        stdout.contains(&format!("commit {old}  this commit's tree does not load")),
        "the finding names the commit: {stdout}"
    );
    assert!(
        stdout.contains("start it after that commit; otherwise put that change in the branch's"),
        "a manifest the tip checker refuses is a history edit: {stdout}"
    );
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: a commit of the range whose tree holds no manifest, as one from before the project
/// adopted it, is a finding naming its repair: the range starts after the commit that adds the
/// manifest, or the branch puts the manifest in its first commit. A manifest the tip checker
/// refuses names the other repair, which the test above holds. Mutation checked: the two causes
/// given one repair.
#[test]
fn a_commit_holding_no_manifest_names_the_range_or_the_first_commit_as_its_repair() {
    let history = History::new("commit-before-adoption");
    history.write("README.md", "# before\n");
    let base = history.commit("A file before the manifest\n");
    history.write("notes.txt", "still before\n");
    let before = history.commit("Another file before the manifest\n");
    tiny_project(&history, false);
    history.commit("The project adopts the manifest\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    let finding = lines
        .iter()
        .position(|l| {
            l.starts_with(&format!(
                "commit {before}  this commit's tree does not load"
            ))
        })
        .expect("a finding naming the commit");
    assert!(
        lines[finding].ends_with("its tree holds no knowledge-architect.toml"),
        "{stdout}"
    );
    assert!(
        lines[finding + 1].contains(
            "where the range reaches back before the commit that adds the manifest, start it"
        ),
        "{stdout}"
    );
}

/// The claim: `check --staged` over an index that holds no manifest refuses with the cause and,
/// on the line under it, the repair that fits it: staging the manifest.
#[test]
fn check_staged_names_the_repair_of_a_manifest_the_index_lacks() {
    let history = History::new("staged-no-manifest");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    history.git(&["rm", "-q", "--cached", "knowledge-architect.toml"]);
    let (stdout, stderr, code) = history.run(&["check", "--staged"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(
        stderr.contains(
            "the staged tree cannot be judged: its tree holds no knowledge-architect.toml\n       \
             stage knowledge-architect.toml"
        ),
        "{stderr}"
    );
}

/// The claim: a commit whose tree carries a finding fails the run with that
/// finding, named by the commit and the file, and its message is still judged.
///
/// The tip checker judges every commit of the branch, so a tree that fails at any commit is a
/// finding of the branch. Its message is judged too, since the tree reached the last phase and
/// its table is complete: a dangling reference in it is reported beside the tree's own.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-middle-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let mid = history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/note.md");
    let fixed = history.commit("The note leaves\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "{mid} failed: its tree fails 1 finding(s); its message carries 1 finding(s)"
        )),
        "{stdout}"
    );
    assert!(stdout.contains(&format!("{fixed} passed")), "{stdout}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    // The tree's finding, named by the commit and by the file inside it.
    assert!(
        stdout.contains(&format!("commit {mid}: docs/note.md:3")),
        "the tree's finding names the commit and the file: {stdout}"
    );
    // The message's finding, on line three of the message.
    assert!(stdout.contains(&format!("commit {mid}:3")), "{stdout}");
    assert!(stdout.contains("no-such-message-ref"), "{stdout}");
}

/// The claim: a commit whose tree stops before the last phase fails the run,
/// and its message is judged against nothing, which the run says.
///
/// Its entity table is incomplete, so a finding against the message would be computed over
/// what the walk could not read. The tree's own findings are what is reported.
#[test]
fn a_tree_that_stops_early_fails_and_its_message_is_not_judged() {
    let history = History::new("commit-middle-stops");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes("docs/latin1.md", b"# A note\n\ncaf\xe9\n");
    let mid =
        history.commit("A note that is not text\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/latin1.md");
    history.commit("The note leaves\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{mid} failed: its tree stops at phase 2")),
        "{stdout}"
    );
    assert!(stdout.contains("latin1.md"), "{stdout}");
    assert!(
        !stdout.contains("no-such-message-ref"),
        "no finding computed over the incomplete table: {stdout}"
    );
}

/// The claim: a tree entry the walk reads as a document and whose blob is not text is a
/// finding of that tree, so the commit fails for it rather than being judged clean over a
/// document nothing read.
#[test]
fn a_commit_holding_a_blob_that_is_not_text_fails_its_tree() {
    let history = History::new("commit-blob");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write_bytes(
        "docs/latin1.md",
        b"# A note\n\nOne byte of Windows-1252: caf\xe9.\n",
    );
    let sha = history.commit("A note that is not text is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "{sha} failed: its tree stops at phase 2 with 1 finding(s)"
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "this file's bytes are not UTF-8, so no check reads it\n    → re-encode it as UTF-8"
        ),
        "{stdout}"
    );
}

/// The claim: a walked tree entry whose blob git's object store does not hold is a finding of
/// its tree naming that cause and its repair, restoring the object, and not the repair of bytes
/// that are not UTF-8. Mutation checked: every entry with no text read as bytes that are not
/// UTF-8.
#[test]
fn a_commit_whose_walked_blob_is_missing_names_the_object_store() {
    let history = History::new("commit-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("docs/gone.md", "# Gone\n\nA note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    let out = Command::new("git")
        .args(["rev-parse", "HEAD:docs/gone.md"])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    let blob = String::from_utf8_lossy(&out.stdout).trim().to_string();
    std::fs::remove_file(
        history
            .repo
            .path()
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]),
    )
    .expect("the loose object of the note");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{sha} failed: its tree stops at phase 2")),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "git's object store holds no blob for this tree entry\n    → restore the missing object"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("not UTF-8"), "{stdout}");
}

/// The claim: a tree entry outside the walk whose blob git's object store does not hold is a
/// finding of its tree whose repair names restoring the object, beside the repair of a file the
/// working tree refuses, and not that one alone. Mutation checked: the outside arm's action in
/// `tree` reduced to its first case.
#[test]
fn a_commit_whose_unwalked_blob_is_missing_is_told_to_restore_it() {
    let history = History::new("commit-outside-blob-missing");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("notes/gone.txt", "A note whose object is lost.\n");
    let sha = history.commit("A note is added\n");
    let out = Command::new("git")
        .args(["rev-parse", "HEAD:notes/gone.txt"])
        .current_dir(history.repo.path())
        .output()
        .expect("git runs");
    let blob = String::from_utf8_lossy(&out.stdout).trim().to_string();
    std::fs::remove_file(
        history
            .repo
            .path()
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]),
    )
    .expect("the loose object of the note");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{sha} failed: its tree stops at phase 2")),
        "{stdout}"
    );
    let finding = stdout
        .split("notes/gone.txt  ")
        .nth(1)
        .unwrap_or_else(|| panic!("no finding on the note: {stdout}"));
    let repair = finding
        .lines()
        .nth(1)
        .unwrap_or_else(|| panic!("no repair line: {stdout}"));
    assert!(
        finding.starts_with("this file is outside the walk and could not be read")
            && finding.lines().next().is_some_and(
                |l| l.ends_with("git's object store holds no blob for this tree entry")
            ),
        "{stdout}"
    );
    assert!(
        repair.contains("restore the missing object, which `git fsck` names"),
        "{stdout}"
    );
}

/// The claim: a last commit whose tree stops before the last phase fails the run like any other
/// commit, and has its message judged against nothing rather than against the incomplete entity
/// table.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The new decision is defined in a file the walk cannot read, so against the table the
    // reference would dangle; the message is right, and the tree is what is wrong.
    history.write_bytes(
        "docs/new.md",
        b"# New\n\n### A new decision `##new-one`\n\ncaf\xe9\n",
    );
    let sha = history.commit("Adds `design@tiny@new-one`\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!(
            "{sha} failed: its tree stops at phase 2 with 1 finding(s); its message was judged \
             against nothing"
        )),
        "{stdout}"
    );
    assert!(
        !stdout.contains("is referenced and"),
        "no finding computed over the incomplete table: {stdout}"
    );
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: the range's last commit is judged like every other: its failing tree is a
/// finding naming the commit, and exit 1.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // A live document naming a decision nothing defines: one `references` finding, in the
    // tree rather than in the message.
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let sha = history.commit("A note is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{sha} failed: its tree fails 1 finding(s)")),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with(&format!("commit {sha}: docs/note.md"))),
        "{stdout}"
    );
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: `commits` reads every checker directory it is given as data in each commit's
/// tree, per `design@check@checker-source-literals-are-data`, and not only the first.
///
/// The binary compiles its own directories in, and they are not inside a temporary history,
/// so this calls the library with directories inside it. Two tool directories each hold a
/// Rust source whose unbound string literal names a decision nothing defines, in a commit whose
/// successor removes them, so only that commit's tree can fail.
#[test]
fn commits_reads_every_checker_directory_as_data_in_each_commits_tree() {
    let history = History::new("commit-checker-dirs");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    for tool in ["tool-a", "tool-b"] {
        history.write(
            &format!("{tool}/src/lib.rs"),
            "pub fn f() {\n    println!(\"{}\", \"`design@tiny@no-such-decision`\");\n}\n",
        );
    }
    history.commit("Two tools are added\n");
    history.remove("tool-a/src/lib.rs");
    history.remove("tool-b/src/lib.rs");
    history.commit("The tools are removed\n");
    let manifest = knowledge_architect::Manifest::find(&history.dir).expect("the manifest");
    let range = format!("{base}..HEAD");
    let (a, b) = (history.dir.join("tool-a"), history.dir.join("tool-b"));
    let judge = |dirs: &[&Path]| {
        let command =
            knowledge_architect::cli::Command::Commits(knowledge_architect::cli::CommitsArgs {
                range: range.clone(),
            });
        knowledge_architect::cli::run(command, &manifest, dirs, &mut []).expect("the run completes")
    };
    // The literals are live where no directory covers them, so the fixture can fail.
    assert_eq!(judge(&[]), std::process::ExitCode::FAILURE);
    assert_eq!(judge(&[&a]), std::process::ExitCode::FAILURE);
    assert_eq!(judge(&[&a, &b]), std::process::ExitCode::SUCCESS);
}

/// The claim: a commit whose manifest fails phase 1 is read no further and serves as no
/// parent, per `design@check@message-references-resolve-in-either-tree`. The next commit's
/// message then resolves against its own tree alone, so naming an entry that only the failed
/// tree held dangles.
#[test]
fn a_tree_whose_phase_one_fails_serves_as_no_parent() {
    let history = History::new("commit-phase-one-parent");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let manifest =
        std::fs::read_to_string(history.dir.join("knowledge-architect.toml")).expect("manifest");
    history.write("knowledge-architect.toml", &format!("{manifest}\n[lint]\n"));
    let failed = history.commit("A table no extension claims\n");
    history.write("knowledge-architect.toml", &manifest);
    history.remove("docs/open-issues/a-closable-issue.md");
    // The escape names a path this tree holds, so a real parent refuses it as the next tree
    // does and the finding stands; an empty tree kept as a parent would accept it and drop it.
    let next =
        history.commit("Closes `issue@tiny@a-closable-issue`. See `path@elsewhere@README.md`.\n");
    history.commit("The last commit\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("{failed} failed: its tree stops at phase 1")),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with(&format!("commit {next}:"))
                && l.contains("issue@tiny@a-closable-issue")),
        "{stdout}"
    );
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with(&format!("commit {next}:"))
                && l.contains("path@elsewhere@README.md")),
        "{stdout}"
    );
}

/// The claim: where HEAD sits changes nothing. A HEAD checked out inside the range is judged
/// like any other commit: its failing tree is a finding naming it, and exit 1.
#[test]
fn a_head_inside_the_range_is_judged_like_any_other_commit() {
    let history = History::new("commit-head-inside");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    let planted = history.commit("A note is added\n");
    history.remove("docs/note.md");
    let last = history.commit("The note is removed\n");
    history.git(&["checkout", "-q", "--detach", &planted]);
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..{last}")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout
            .lines()
            .any(|l| l.starts_with(&format!("commit {planted}: docs/note.md"))),
        "{stdout}"
    );
    assert!(stdout.contains(&format!("{last} passed")), "{stdout}");
    let verdict = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(verdict.starts_with("FAILED"), "{verdict}");
}

/// The claim: a last commit whose tree cannot be assembled at all is a finding of the run, like
/// any other commit's, and the commits before it are still printed.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let good = history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    let bad = history.commit("The manifest goes back to a shape this tool refuses\n");
    // The working tree gets a manifest again: the binary locates its project by reading one,
    // so a tree whose manifest does not load refuses before any range is walked. What is under
    // test is the last commit's tree, which keeps it.
    tiny_project(&history, false);

    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("{good} passed")), "{stdout}");
    assert!(
        stdout.contains(&format!("{bad} failed: its tree does not load")),
        "{stdout}"
    );
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The claim: a `#` line a commit actually holds is judged like any other line.
///
/// Git's default cleanup for `-m` is whitespace-only, so such a line reaches the commit.
/// `commits` reads the message the commit holds and cleans nothing, or a `CR:` marker on such a
/// line would leave the regime in silence.
#[test]
fn a_hash_line_a_commit_holds_is_judged_and_not_cleaned_away() {
    let history = History::new("commit-hash-line");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\n# A line naming `design@tiny@no-such-thing`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains(&format!("commit {sha}:3")), "{stdout}");
    assert!(stdout.contains("no-such-thing"), "{stdout}");
}

/// The claim: a project vendored under its repository is judged from its own paths.
///
/// Every git question a per-commit read asks is answered relative to the working directory —
/// `ls-tree` is scoped to it and names entries relative to it, and a blob is asked for as
/// `<sha>:./<path>`. Asked repository-relative instead, the listing carries a prefix the
/// manifest never declares, so every document falls out of the walk and every reference in a
/// message dangles while the working tree's own `check` passes.
#[test]
fn a_project_vendored_under_its_repository_is_judged_from_its_own_paths() {
    let history = History::at("commit-nested", "vendored");
    tiny_project(&history, false);
    // A file at the repository root, outside the project: nothing about it may reach the walk.
    std::fs::write(history.repo.path().join("outside.md"), "# Outside\n").expect("a file outside");
    let base = history.commit("The project is created\n");
    let sha = history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");

    let (clean, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "the working tree is clean: {clean}{stderr}");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "and so is the commit's tree: {stdout}{stderr}");
    assert!(stdout.contains(&format!("{sha} passed")), "{stdout}");
    assert!(
        !stdout.contains("its own tree fails"),
        "the listing carried no repository prefix: {stdout}"
    );
}

#[test]
fn an_empty_range_is_a_pass_that_says_it_judged_nothing() {
    let history = History::new("commit-empty");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["commits", "HEAD..HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("no commit is in range"), "{stdout}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

#[test]
fn a_range_that_does_not_resolve_could_not_run() {
    let history = History::new("commit-bad-range");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["commits", "origin/nowhere..HEAD"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(stderr.contains("does not resolve"), "{stderr}");
    assert!(
        stderr.contains("fetch each revision the range names, or correct the name"),
        "{stderr}"
    );
}

/// A reader that closes the pipe early ends the run quietly with exit 2, never with a panic
/// on stderr: `cargo klarch model | head` is how a citation is located, and the panic the
/// standard print macros raise on a broken pipe made that idiom print a backtrace hint.
#[test]
fn a_closed_stdout_ends_the_run_quietly_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["model"])
        .current_dir(&project.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        !stderr.contains("panicked") && !stderr.contains("Broken pipe"),
        "the closed pipe must not be reported: {stderr}"
    );
}

/// The claim: a command of `query`, which holds a copy of the writer, ends the same way, per
/// `design@cli@exit-code-ladder`. Mutation checked: exit 0 in that copy.
#[test]
fn a_closed_stdout_ends_a_command_over_the_record_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["anchors"])
        .current_dir(&project.dir)
        .stdout(writer)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.is_empty(),
        "the closed pipe is not reported: {stderr}"
    );
}

/// The claim: a file in the installer's namespace that this version does not ship fails the check
/// in the last phase, and is not walked as a document; `install-agent-skills` removes it and leaves a
/// project's own skill, and the check then passes. Per `design@check@owned-namespace-check` and
/// `design@check@installed-files-compared-by-bytes`.
/// Mutations: dropping the namespace from the walk's exclusions walks the stray file as a
/// document; dropping the unshipped branch of the installed-file check lets the first run pass.
#[test]
fn a_stray_file_in_the_installers_namespace_fails_the_check_and_the_install_removes_it() {
    let sandbox = Sandbox::seeded(
        "stray-installed",
        "minimal",
        &[
            (
                ".claude/agents/knowledge-architect-stray.md",
                "a reference `design@nowhere@nothing` that is read by nothing\n",
            ),
            (".claude/skills/project-own/SKILL.md", "# Project skill\n"),
        ],
    );
    sandbox.serve_claude();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    // The stray file, and each shipped file the copy does not hold yet.
    let expected = format!(
        "FAILED: {} findings above",
        knowledge_architect_agent_skills::FILES.len() + 1
    );
    assert!(out.contains(&expected), "{out}");
    assert!(!out.contains("phase 2:"), "{out}");
    assert!(
        out.contains(".claude/agents/knowledge-architect-stray.md  this file sits in the installer's namespace"),
        "{out}"
    );
    let (out, stderr, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("deleted  .claude/agents/knowledge-architect-stray.md"),
        "{out}"
    );
    assert!(!sandbox
        .path(".claude/agents/knowledge-architect-stray.md")
        .exists());
    assert!(sandbox.path(".claude/skills/project-own/SKILL.md").exists());
    // git still lists the deleted file until the deletion is staged, and the check says so.
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("the deletion is not staged"), "{out}");
    assert!(out.contains("→ stage the deletion"), "{out}");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
}

/// The claim: `commits` does not compare a commit's installed files, so a commit holding a file of
/// the installer's namespace that the running version does not ship is judged on its message and
/// its documents alone, while `check` on the working tree still reports it. Per
/// `design@check@only-check-compares-installed-files`. Mutation: giving the per-commit inputs the installed set
/// fails the range.
#[test]
fn commits_does_not_compare_installed_files_and_check_does() {
    let history = History::new("commit-installed");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The harness is declared after the base commit: the range is judged with nothing of the
    // shipped set installed, which `check` reports and `commits` does not.
    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest.replace("harness = []", "harness = [\"claude\"]"),
    );
    history.write(
        ".claude/agents/knowledge-architect-older.md",
        "an installed file of another version\n",
    );
    history.commit("An installed file of another version is committed\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (stdout, _, code) = history.run(&["check"]);
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.contains("does not ship it"), "{stdout}");
}

/// The claim: under `harness = []` a component owes no CLAUDE.md, the namespace is walked like any
/// other path, and the install writes and deletes nothing. Mutations: requiring the compiled
/// document set regardless of the harness, or running the install without its harness guard,
/// each fail a case.
#[test]
fn no_harness_owes_no_claude_md_and_installs_nothing() {
    let sandbox = Sandbox::seeded(
        "no-harness",
        "minimal",
        &[(
            ".claude/agents/knowledge-architect-kept.md",
            "# A file the project keeps\n",
        )],
    );
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    assert!(manifest.contains("[agents]\nharness = []\n"), "{manifest}");
    std::fs::remove_file(sandbox.path("CLAUDE.md")).expect("the root CLAUDE.md is removed");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, stderr, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.contains("nothing was installed"), "{out}");
    assert!(sandbox
        .path(".claude/agents/knowledge-architect-kept.md")
        .exists());
}

/// The claim: the binary hands the check and the install the files this version ships. Before
/// the install, the check reports each one missing; the install writes each, rendered with the
/// project's command, here the default; then the check passes. Per
/// `design@check@installed-files-compared-by-bytes`. Rendering with a declared command is a unit test of
/// `agents`. Mutations: handing `Gathered` an empty set instead of
/// `agents::shipped` lets the first check pass; handing the install an empty set writes nothing.
#[test]
fn the_check_and_the_install_receive_the_shipped_set() {
    let files = knowledge_architect_agent_skills::FILES;
    assert!(
        !files.is_empty(),
        "this version ships no file, so the test proves nothing"
    );
    let sandbox = Sandbox::new("shipped-set", "minimal");
    sandbox.serve_claude();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.contains(&format!("FAILED: {} findings above", files.len())),
        "{out}"
    );
    for (rel, _) in files {
        assert!(out.contains(rel), "{rel} is not reported missing:\n{out}");
    }
    let (out, stderr, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for (rel, template) in files {
        assert!(out.contains(&format!("wrote    {rel}")), "{out}");
        let installed = std::fs::read_to_string(sandbox.path(rel)).expect("an installed file");
        assert_eq!(
            installed,
            template
                .replace("{{command}}", "klarch")
                .replace("\r\n", "\n"),
            "{rel}"
        );
    }
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
}

/// Every file under `dir` with its bytes, `.git` left out.
fn tree_bytes(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).expect("a readable directory") {
            let path = entry.expect("a directory entry").path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("a readable file");
                out.insert(
                    path.strip_prefix(dir)
                        .expect("under the copy")
                        .to_path_buf(),
                    bytes,
                );
            }
        }
    }
    out
}

/// The claim: a writer refuses over an incomplete model. `index` over `unsound`, which stops at
/// phase 2, exits 2, says why, and writes nothing.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let before = tree_bytes(&sandbox.dir);
    let (out, err, code) = sandbox.run(&["index"]);
    assert_eq!(code, 2, "stdout:\n{out}\nstderr:\n{err}");
    assert!(err.contains("the model is incomplete"), "{err}");
    assert!(err.contains("Nothing was written."), "{err}");
    assert!(tree_bytes(&sandbox.dir) == before, "index changed the tree");
}

/// The claim: `--version` answers from any directory, project or not, with the version of the
/// package the binary was built from, so a session can ask which checker ran rather than read the
/// project's pin. Shown to fail before the flag existed: clap refused the argument and exited 2.
#[test]
fn the_binary_reports_its_version_from_anywhere() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-version-").expect("a scratch directory");
    let (out, err, code) = run_in(nowhere.path(), &["--version"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.trim(),
        format!("klarch {}", env!("CARGO_PKG_VERSION")),
        "{out}"
    );
}

/// The issue the `--fix` tests retitle, and the index that lists it.
const FIX_ISSUE: &str = "docs/open-issues/the-mock-has-one-issue.md";
const FIX_INDEX: &str = "docs/open-issues/index.md";

/// A copy of `minimal` whose issue is retitled, so its index is stale.
fn stale_index(tag: &str) -> Sandbox {
    let sandbox = Sandbox::new(tag, "minimal");
    let issue = std::fs::read_to_string(sandbox.path(FIX_ISSUE)).expect("the mock's issue");
    sandbox.write(
        FIX_ISSUE,
        &issue.replace(
            "# The mock has one issue so the register is not empty",
            "# A retitled issue",
        ),
    );
    sandbox.stage();
    sandbox
}

/// The claim: `check --fix` rewrites a stale generated index, lists it, and the run then passes,
/// so an edit cycle is one command. Mutation checked: skipping the write of the generated list
/// leaves the index stale, and the run exits 1.
///
/// The claim: the stale index's finding names the repair and no cause, per
/// `design@check@finding-names-the-repair`. The action line is asserted whole, its line
/// break included, so a cause appended to it fails the test.
#[test]
fn check_fix_rewrites_a_stale_index_and_the_run_passes() {
    let sandbox = stale_index("fix-stale");
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("the generated file is out of date\n    → run `klarch index`\n"),
        "{out}"
    );
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains(&format!("fixed: wrote {FIX_INDEX} (regenerated)")),
        "{out}"
    );
    assert!(out.trim_end().ends_with("PASSED: no findings"), "{out}");
    let index = std::fs::read_to_string(sandbox.path(FIX_INDEX)).expect("the index");
    assert!(index.contains("A retitled issue"), "{index}");
}

/// The claim: the stale index's action names the command the project declares, not the
/// default one, so a project that runs the checker through its own command is told that one.
#[test]
fn the_stale_index_action_names_the_declared_command() {
    let sandbox = stale_index("stale-command");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "name = \"minimal\"\n",
            "name = \"minimal\"\ncommand = \"probe klarch\"\n",
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("the generated file is out of date\n    → run `probe klarch index`\n"),
        "{out}"
    );
}

/// The claim: a finding of phases 1 to 3 stops a `--fix` run before any generated file is
/// written, so no writer writes over an incomplete model. Mutation checked: removing the gate's
/// stop writes the index over the incomplete model.
#[test]
fn check_fix_writes_no_generated_file_over_an_incomplete_model() {
    let sandbox = stale_index("fix-incomplete");
    std::fs::remove_file(sandbox.path("docs/rejected.md")).expect("a register home is removed");
    sandbox.stage();
    let before = std::fs::read(sandbox.path(FIX_INDEX)).expect("the index");
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("phase 2:"), "{out}");
    assert!(!out.contains("fixed:"), "{out}");
    assert_eq!(
        std::fs::read(sandbox.path(FIX_INDEX)).expect("the index"),
        before
    );
}

/// The claim: with nothing to fix, `check --fix` prints exactly what `check` prints and exits as
/// it does. Mutation checked: an install run whenever the project serves a harness is still
/// silent here, but printing a header before the report fails the comparison.
#[test]
fn check_fix_with_nothing_to_fix_is_a_plain_check() {
    let sandbox = Sandbox::new("fix-nothing", "minimal");
    let plain = sandbox.run(&["check"]);
    let fixed = sandbox.run(&["check", "--fix"]);
    assert_eq!(plain.2, 0, "{}{}", plain.0, plain.1);
    assert_eq!(fixed, plain);
}

/// The claim: `check --fix` installs an installed file that differs from the shipped text, lists
/// it, and the run passes. Mutation checked: skipping the install when it is needed leaves the
/// finding, and the run exits 1.
#[test]
fn check_fix_installs_a_differing_installed_file() {
    let sandbox = Sandbox::new("fix-installed", "minimal");
    sandbox.serve_claude();
    let (out, err, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{err}");
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    sandbox.write(rel, "an edit the install overwrites\n");
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains(&format!("fixed: wrote {rel} (installed)")),
        "{out}"
    );
}

/// The claim: `check --fix` repairs the installed files before the gate of phases 1 to 3, per
/// `design@check@fix-before-the-checks`: a tree that stops at phase 2 still has them repaired, since
/// their bytes do not depend on the model, and the run reports the stop. Mutation checked: running
/// the repair after the gate leaves the edit in place.
#[test]
fn check_fix_repairs_the_installed_files_before_the_gate() {
    let sandbox = harnessed("fix-before-the-gate");
    let (rel, shipped) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    sandbox.write(rel, "an edit\n");
    std::fs::remove_file(sandbox.path("README.md")).expect("a required document");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("phase 2:"), "{out}");
    assert!(
        out.contains(&format!("fixed: wrote {rel} (installed)")),
        "{out}"
    );
    assert_eq!(
        std::fs::read_to_string(sandbox.path(rel)).expect("the installed file"),
        shipped
            .replace("{{command}}", "klarch")
            .replace("\r\n", "\n")
    );
}

/// A note citing what no entry defines, so a tree has a finding of the reference check.
const UNRESOLVED_NOTE: &str = "A reference to `issue@minimal@no-such-entry`.\n";

/// The claim: an installed file that differs is a finding of the last phase, listed with a
/// reference finding of the same tree. Mutation checked: `foundation` of the checks stopping on the
/// family's findings lists the install finding alone, in phase 2.
#[test]
fn a_differing_installed_file_is_listed_beside_a_reference_finding() {
    let sandbox = harnessed("installed-differs");
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    sandbox.write(rel, "an edit\n");
    sandbox.write("docs/note.md", UNRESOLVED_NOTE);
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains("phase 2:"), "{out}");
    assert!(
        out.contains(&format!("{rel}  this installed file differs")),
        "{out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");
    assert!(out.contains("FAILED: 2 findings above"), "{out}");
    assert!(
        out.find("this installed file differs") < out.find("no-such-entry"),
        "the install finding is listed first: {out}"
    );
}

/// The claim: a shipped file deleted with the deletion staged is a finding of the last phase, and a
/// reference to the skill it defined is reported beside it as unresolved, since the model is built
/// over the tree as it is, and names the install as its repair. Mutations checked: `foundation` of
/// the checks stopping on the family's findings lists the install finding alone, in phase 2; the
/// repair text with no case for the namespace fails the last assertion.
#[test]
fn a_missing_shipped_file_is_listed_beside_the_references_to_what_it_defined() {
    let sandbox = harnessed("installed-missing");
    let (rel, name) = knowledge_architect_agent_skills::FILES
        .iter()
        .find_map(|(path, _)| {
            let name = path
                .strip_prefix(".claude/skills/")?
                .strip_suffix("/SKILL.md")?;
            Some((*path, name))
        })
        .expect("this version ships a skill");
    sandbox.write("docs/note.md", &format!("See `skill@{name}`.\n"));
    std::fs::remove_file(sandbox.path(rel)).expect("the installed skill");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains("phase 2:"), "{out}");
    assert!(
        out.contains(&format!("{rel}  ")) && out.contains("no installed copy"),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.starts_with("docs/note.md") && l.contains(name)),
        "{out}"
    );
    assert!(
        out.contains("run `install-agent-skills` if the installed skill is missing"),
        "{out}"
    );
}

/// The claim: `commits` reports a commit's tree whose row keeps the root CLAUDE.md out under the
/// `claude` harness, as `check` does, in phase 2. Mutation checked: removing the finding from
/// `tree::check` passes the range.
#[test]
fn commits_reports_a_tree_whose_row_keeps_the_root_claude_md_out() {
    let history = History::new("commit-row-claude");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let manifest = std::fs::read_to_string(history.dir.join("knowledge-architect.toml"))
        .expect("the manifest");
    history.write(
        "knowledge-architect.toml",
        &manifest
            .replace("harness = []", "harness = [\"claude\"]")
            .replace("skip-files = []", "skip-files = [\"CLAUDE.md\"]"),
    );
    history.write("CLAUDE.md", "# A project\n");
    history.commit("A row keeps the root document out\n");
    let (stdout, _, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}");
    assert!(stdout.contains("its tree stops at phase 2"), "{stdout}");
}

/// The claim: `index` writes over a stale install, since the family is no part of the gate of phases
/// 1 to 3. Mutation checked: the foundation of the gate stopping on the family exits 2 and writes
/// nothing.
#[test]
fn index_writes_over_a_stale_install() {
    let sandbox = harnessed("index-stale-install");
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    sandbox.write(rel, "an edit\n");
    let issue = std::fs::read_to_string(sandbox.path(FIX_ISSUE)).expect("the mock's issue");
    sandbox.write(
        FIX_ISSUE,
        &issue.replace(
            "# The mock has one issue so the register is not empty",
            "# A retitled issue",
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{out}{err}");
    let index = std::fs::read_to_string(sandbox.path("docs/open-issues/index.md"))
        .expect("the register's index");
    assert!(index.contains("A retitled issue"), "{index}");
}

/// The claim: `index --staged` writes into git's index over a stale install staged. Mutation
/// checked: the foundation of `commit_tree` stopping on the family exits 2 and stages nothing.
#[test]
fn index_staged_writes_over_a_stale_install() {
    let sandbox = harnessed("index-staged-stale-install");
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    sandbox.write(rel, "an edit\n");
    let issue = std::fs::read_to_string(sandbox.path(FIX_ISSUE)).expect("the mock's issue");
    sandbox.write(
        FIX_ISSUE,
        &issue.replace(
            "# The mock has one issue so the register is not empty",
            "# A retitled issue",
        ),
    );
    sandbox.stage();
    let before = index_lines(&sandbox);
    let (out, err, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{err}");
    let changed: Vec<String> = changed_lines(&before, &index_lines(&sandbox))
        .into_iter()
        .map(|l| l.split('\t').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(changed, vec!["docs/open-issues/index.md".to_string()]);
}

/// The claim: `--fix` belongs to `check` alone; `commits` judges history and refuses it, which
/// clap answers with exit 2.
#[test]
fn commits_takes_no_fix() {
    let (_, err, code) = run("minimal", &["commits", "--fix", "HEAD"]);
    assert_eq!(code, 2, "{err}");
}

/// The claim: on a harnessed tree the check passes, `check --fix` touches nothing and prints what
/// `check` prints. Mutation checked: putting every listed shipped file in the repairs, whatever
/// its bytes, prints `fixed:` lines and fails the comparison.
#[test]
fn check_fix_on_a_clean_harnessed_tree_is_a_plain_check() {
    let sandbox = harnessed("fix-harnessed");
    let before = tree_bytes(&sandbox.path(".claude"));
    let plain = sandbox.run(&["check"]);
    assert_eq!(plain.2, 0, "{}{}", plain.0, plain.1);
    assert_eq!(sandbox.run(&["check", "--fix"]), plain);
    assert_eq!(tree_bytes(&sandbox.path(".claude")), before);
}

/// The claim: `check --fix` never deletes a file of the installer's namespace that git does not
/// list, such as an ignored editor swap file the check never reports. Mutation checked: judging
/// the namespace from the filesystem, as the install does, deletes it.
#[test]
fn check_fix_never_deletes_an_ignored_file_in_the_namespace() {
    let sandbox = harnessed("fix-ignored");
    sandbox.write(".gitignore", "*.swp\n");
    let swap = ".claude/skills/knowledge-architect-design/.SKILL.md.swp";
    sandbox.write(swap, "my unsaved edits\n");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains("fixed:"), "{out}");
    assert!(sandbox.path(swap).exists());
}

/// The claim: `check --fix` deletes an unshipped file git lists in the namespace and lists the
/// removal; the deletion is unstaged, so the check reports it in the last phase, which the run
/// reaches, so the stale generated file is written in that same run; after `git add` a second run
/// passes. Mutations checked: dropping the removal line fails it; stopping `foundation` on the
/// family's findings leaves the index unwritten. Not counting a removal as a write survives here:
/// it changes the exit code only when a later write fails, which this case does not reach.
#[test]
fn check_fix_removes_an_unshipped_file_and_writes_the_generated_files_in_that_run() {
    let sandbox = harnessed("fix-removed");
    let stray = ".claude/agents/knowledge-architect-retired.md";
    sandbox.write(stray, "a file an older version shipped\n");
    let issue = std::fs::read_to_string(sandbox.path(FIX_ISSUE)).expect("the mock's issue");
    sandbox.write(
        FIX_ISSUE,
        &issue.replace(
            "# The mock has one issue so the register is not empty",
            "# A retitled issue",
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("fixed: removed {stray} (installed)")),
        "{out}"
    );
    assert!(out.contains("the deletion is not staged"), "{out}");
    assert!(out.contains("(regenerated)"), "{out}");
    assert!(!out.contains("phase 2:"), "{out}");
    assert!(!sandbox.path(stray).exists());
    let index = std::fs::read_to_string(sandbox.path("docs/open-issues/index.md"))
        .expect("the register's index");
    assert!(index.contains("A retitled issue"), "{index}");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: when a write fails after another file was written, `check --fix` lists what it
/// wrote and exits 1, since 2 would promise an untouched tree. The write fails because a file
/// stands where the last shipped file's directory goes. Mutations checked: exiting 2 whatever was
/// written, or dropping the error, each fail it.
#[test]
fn check_fix_exits_one_when_a_write_fails_after_a_write() {
    let sandbox = Sandbox::new("fix-partway", "minimal");
    sandbox.serve_claude();
    let (last, _) = knowledge_architect_agent_skills::FILES
        .last()
        .expect("this version ships a file");
    let parent = Path::new(last)
        .parent()
        .and_then(Path::to_str)
        .expect("the last shipped file sits in a directory");
    sandbox.write(parent, "a file where a directory goes\n");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("fixed: wrote"), "{out}");
    assert!(err.contains(parent), "{err}");
}

/// The claim: a directory at the path of a shipped file is left alone by `check --fix` and named
/// with its repair, whether git lists the path or not: the run exits 1, writes nothing over it, and
/// the finding says a directory stands there. Mutations checked: the unlisted arm of `repairs`
/// writing over a directory exits 2 with an OS error; the listed-directory arm of the check
/// reporting the file as differing loses the directory from the message.
#[test]
fn check_fix_leaves_a_directory_at_a_shipped_path_and_names_it() {
    let (rel, _) = knowledge_architect_agent_skills::FILES
        .first()
        .expect("this version ships a file");
    for listed in [false, true] {
        let sandbox = harnessed(if listed {
            "fix-dir-listed"
        } else {
            "fix-dir-unlisted"
        });
        if listed {
            std::fs::remove_file(sandbox.path(rel)).expect("the installed file");
        } else {
            sandbox.git(&["rm", "-q", "--cached", rel]);
            std::fs::remove_file(sandbox.path(rel)).expect("the installed file");
        }
        std::fs::create_dir_all(sandbox.path(rel)).expect("a directory in the file's place");
        let (out, err, code) = sandbox.run(&["check", "--fix"]);
        assert_eq!(code, 1, "listed {listed}: {out}{err}");
        assert!(!out.contains(&format!("fixed: wrote {rel}")), "{out}");
        assert!(out.contains("directory"), "listed {listed}: {out}");
        assert!(sandbox.path(rel).is_dir());
    }
}

/// The claim: a generated destination that is a symlink is refused before anything is written,
/// and with nothing written the run exits 2. Mutations checked: dropping the symlink refusal
/// writes through the link, outside the project; exiting 1 whatever was written fails the code.
#[test]
fn check_fix_refuses_a_symlinked_destination_and_writes_nothing() {
    let sandbox = stale_index("fix-symlink");
    let outside = sandbox.outside("outside.md");
    std::fs::write(&outside, "outside the project\n").expect("a file outside the project");
    std::fs::remove_file(sandbox.path(FIX_INDEX)).expect("the index is removed");
    link_file(&outside, sandbox.path(FIX_INDEX));
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_INDEX}\"]"),
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("symlink"), "{err}");
    assert_eq!(
        std::fs::read_to_string(&outside).expect("the outside file"),
        "outside the project\n"
    );
}

/// The claim: a manifest holding a refused declaration makes `check --fix` write nothing, not even
/// the agent files, since the shipped text is rendered with the declared command. Mutation
/// checked: removing the early return installs the files.
#[test]
fn check_fix_over_a_refused_manifest_writes_nothing() {
    let sandbox = Sandbox::new("fix-refused", "minimal");
    sandbox.serve_claude();
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}\n[bogus]\nkey = 1\n"),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains("fixed:"), "{out}");
    assert!(!sandbox
        .path(".claude/knowledge-architect/PRIMER.md")
        .exists());
}

/// The claim: a finding in a file git does not track is followed by one note naming the file
/// as untracked, above the verdict, and naming the findings' own repairs for a file that belongs
/// to the project, since the walk reads it whether or not it is committed; a finding in a tracked
/// file brings no note.
#[test]
fn a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it() {
    // Each finding is an unanchored path into `docs/`, a directory the mock holds.
    let sandbox = Sandbox::seeded("untracked-note", "core", &[("tracked.md", "`docs/a`\n")]);
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(out.contains("tracked.md:1"), "{out}");
    assert!(!out.contains("untracked:"), "{out}");

    // Written after the copy was staged, so git does not track it.
    sandbox.write("scratch.md", "`docs/c`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(out.contains("scratch.md:1"), "{out}");
    let lines: Vec<&str> = out.lines().collect();
    let note = lines
        .iter()
        .position(|l| l.contains("untracked:"))
        .expect("a note naming the untracked file");
    assert_eq!(
        lines[note], "1 file above is untracked: scratch.md",
        "{out}"
    );
    assert!(
        lines[note + 1].contains("repair a file that belongs to the project as its findings say"),
        "{out}"
    );
    assert!(
        lines.last().expect("a verdict").starts_with("FAILED:"),
        "{out}"
    );

    // Two findings in one file name it once, and a second file makes the count plural.
    sandbox.write("scratch.md", "`docs/c`\n`docs/e`\n");
    sandbox.write("other.md", "`docs/g`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l == "2 files above are untracked: other.md, scratch.md"),
        "{out}"
    );
}

/// The claim: a finding with no line, from a run stopped at phase 2, is noted like any other,
/// and a line break in the untracked name is escaped, so the note stays one line.
#[test]
fn the_untracked_note_covers_a_phase_two_stop_and_escapes_the_name() {
    let mut cases = vec![(
        "bytes",
        "bytes.md",
        &b"\xff\xfe\n"[..],
        "1 file above is untracked: bytes.md",
    )];
    // Windows refuses a name that holds a line break, per `design@knowledge-architect@platform-skips`.
    if cfg!(unix) {
        cases.push((
            "name",
            "nl\nname.md",
            b"text\n",
            "1 file above is untracked: nl\\nname.md",
        ));
    }
    for (tag, file, bytes, note) in cases {
        let sandbox = Sandbox::new(&format!("untracked-note-phase-two-{tag}"), "core");
        std::fs::write(sandbox.path(file), bytes).expect("an untracked file");
        let (out, stderr, code) = sandbox.run(&["check"]);
        assert_eq!(code, 1, "{out}{stderr}");
        assert!(out.contains("phase 2:"), "{out}");
        assert!(out.lines().any(|l| l == note), "{out}");
    }
}

/// The claim: an untracked manifest brings no note, since it is read whatever git says of it
/// and neither moving it out nor ignoring it is a way out.
#[test]
fn an_untracked_manifest_brings_no_untracked_note() {
    let sandbox = Sandbox::new("untracked-note-manifest", "core");
    sandbox.git(&["rm", "-q", "--cached", "knowledge-architect.toml"]);
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &format!("{manifest}\n[bogus]\n"),
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(out.contains("knowledge-architect.toml"), "{out}");
    assert!(!out.contains("untracked:"), "{out}");
}

/// Write a copy's manifest with `[project] checker-version` set to `value` exactly, bypassing
/// the pinning every other write of a manifest goes through.
fn pin_copy_to(sandbox: &Sandbox, value: &str) {
    let path = sandbox.path("knowledge-architect.toml");
    let text = std::fs::read_to_string(&path).expect("the manifest");
    let line = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    assert_eq!(text.matches(&line).count(), 1, "{text}");
    let replaced = if value.is_empty() {
        text.replace(&format!("{line}\n"), "")
    } else {
        text.replace(&line, &format!("checker-version = \"{value}\""))
    };
    std::fs::write(&path, replaced).expect("the manifest is rewritten");
}

/// The claim: over a copy of a mock, a pin the binary does not satisfy refuses the run with exit
/// 2 and a message opening with the case: the binary older or newer than the pin, `"fixture"`
/// outside a library, `"self"` where the checker is not built; the pin equal to the binary's
/// version passes. Per `design@check@installed-binary-version-check`.
#[test]
fn a_copy_whose_pin_this_binary_does_not_satisfy_refuses_the_run() {
    let version = env!("CARGO_PKG_VERSION");
    let sandbox = Sandbox::new("pin-refusal", "minimal");
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the pinned copy passes: {out}{err}");
    for (value, opening) in [
        (
            "99.0.0".to_string(),
            format!("this binary runs knowledge-architect {version}, older than the 99.0.0 the manifest pins"),
        ),
        (
            "0.0.1".to_string(),
            format!("this binary runs knowledge-architect {version}, newer than the 0.0.1 the manifest pins"),
        ),
        (
            "fixture".to_string(),
            "\"fixture\" is only valid for a mock project inside a library this binary links".to_string(),
        ),
        (
            "self".to_string(),
            "\"self\" is only valid where the checker is built from this tree".to_string(),
        ),
    ] {
        let copy = Sandbox::new(&format!("pin-refusal-{value}"), "minimal");
        pin_copy_to(&copy, &value);
        let (out, err, code) = copy.run(&["check"]);
        assert_eq!(code, 2, "{value}: {out}{err}");
        assert!(err.contains(&opening), "{value}: {err}");
    }
}

/// The claim: with no key, every command refuses with the key's complaint, a command that reads
/// nothing included.
#[test]
fn a_manifest_without_the_key_refuses_every_command() {
    let sandbox = Sandbox::new("pin-absent", "minimal");
    pin_copy_to(&sandbox, "");
    for args in [
        &["check"][..],
        &["show", "design@minimal@nothing"],
        &["model"],
    ] {
        let (out, err, code) = sandbox.run(args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(
            err.contains("[project] checker-version is absent"),
            "{args:?}: {err}"
        );
    }
}

/// The claim: the install over a project pinning another version refuses, and writes nothing.
#[test]
fn the_install_refuses_another_version_and_writes_nothing() {
    let sandbox = Sandbox::new("pin-install", "minimal");
    sandbox.serve_claude();
    pin_copy_to(&sandbox, "0.0.1");
    let (out, err, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("newer than the 0.0.1 the manifest pins"),
        "{err}"
    );
    assert!(!sandbox.path(".claude").exists(), "nothing was installed");
}

/// The claim: `commits` judges a range whose earlier commit pins another version without
/// comparing that historical pin, so moving the pin fails no earlier commit.
#[test]
fn commits_compares_no_historical_pin() {
    let history = History::new("pin-history");
    tiny_project(&history, false);
    // The base is pinned to this binary, so `commit` regenerates its indexes; the next commit
    // changes the pin alone, which `commit` cannot regenerate over, and needs not.
    let base = history.commit("The project is created\n");
    let manifest = history.dir.join("knowledge-architect.toml");
    let pinned_text = std::fs::read_to_string(&manifest).expect("the manifest");
    let line = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    std::fs::write(
        &manifest,
        pinned_text.replace(&line, "checker-version = \"0.0.1\""),
    )
    .expect("an older pin");
    history.commit("A subject line\n\nThe project pins an older checker.\n");
    std::fs::write(&manifest, &pinned_text).expect("the pin moved");
    history.commit("The pin moves\n\nThe project now pins this checker.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 2 passed, 0 failed"), "{stdout}");
}

/// The claim: the foreign-build refusal comes before the pin's, so over a second checkout whose
/// manifest pins another version, the message names the checkout, not the version.
#[test]
fn a_foreign_build_is_refused_before_its_pin_is_read() {
    let sandbox = Sandbox::seeded(
        "foreign-before-pin",
        "minimal",
        &[(
            "crates/cli/Cargo.toml",
            "[package]\nname = \"knowledge-architect\"\n",
        )],
    );
    pin_copy_to(&sandbox, "0.0.1");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("built from another checkout"), "{stderr}");
    assert!(!stderr.contains("the manifest pins"), "{stderr}");
}

/// `tiny_project` serving the `claude` harness: the manifest declares it, the root CLAUDE.md
/// imports the primer, and the shipped set is installed.
fn tiny_project_serving_claude(history: &History) {
    tiny_project(history, false);
    history.write(
        "knowledge-architect.toml",
        "[project]\nname = \"tiny\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
         [agents]\nharness = [\"claude\"]\n",
    );
    history.write(
        "CLAUDE.md",
        "@.claude/knowledge-architect/PRIMER.md\n\n# tiny\n\n\
         Nothing here holds of any code: this project has none.\n",
    );
    let (out, err, code) = history.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim, per `design@check@import-on-first-line`: `install-agent-skills` says the primer is
/// not imported exactly when the root CLAUDE.md's first line, read as it is on disk, is not the
/// import line; not over a file that cannot be read as text, which `check` reports with its own
/// cause. Mutations: the condition made `if false` fails the second and third cases; the text
/// trimmed at its start fails the third; a failed read taken as an empty file fails the last.
#[test]
fn the_install_names_an_import_line_off_the_first_line_and_nothing_else() {
    let history = History::new("install-import-line");
    tiny_project_serving_claude(&history);
    let said = "does not import the primer on its first line";
    let (out, err, code) = history.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains(said), "{out}");
    for text in [
        "# tiny\n\n@.claude/knowledge-architect/PRIMER.md\n",
        "    @.claude/knowledge-architect/PRIMER.md\n\n# tiny\n",
    ] {
        history.write("CLAUDE.md", text);
        let (out, err, code) = history.run(&["install-agent-skills"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.contains(said), "{text:?}: {out}");
    }
    history.write_bytes(
        "CLAUDE.md",
        b"@.claude/knowledge-architect/PRIMER.md\n\n# tiny\n\ncaf\xe9\n",
    );
    let (out, err, code) = history.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(!out.contains(said), "{out}");
}

/// The claim, per `design@model@installed-entities-from-the-tree`: commit 1 cites a
/// section of an installed skill; commit 2 renames the section in the installed copy and repairs
/// the citation. `commits` judges each commit against its own installed copies, so both pass.
/// Mutation checked: `commit_tree` not handing the commit's installed blobs to the model makes
/// both commits' citations dangle.
#[test]
fn a_branch_that_renames_an_installed_section_passes_commits_on_every_commit() {
    let history = History::new("commits-own-copies");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\n\
         Nothing has lost yet; see `skill@knowledge-architect-review@review-axes`.\n",
    );
    history.commit("Cite a section of an installed skill\n");
    let skill = ".claude/skills/knowledge-architect-review/SKILL.md";
    let text = std::fs::read_to_string(history.dir.join(skill)).expect("the installed skill");
    assert_eq!(text.matches("`##review-axes`").count(), 1, "{text}");
    history.write(skill, &text.replace("`##review-axes`", "`##the-axes`"));
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\n\
         Nothing has lost yet; see `skill@knowledge-architect-review@the-axes`.\n",
    );
    history.commit("Rename the section and repair its citation\n");
    let (out, err, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `show` prints a skill whole and a section of it, and lists what cites each.
/// Mutation checked: the harness arm of `show` removed makes both resolve to nothing.
#[test]
fn show_prints_a_skill_and_one_of_its_sections() {
    let sandbox = harnessed("show-skill");
    sandbox.write(
        "README.md",
        &format!(
            "{}\nSee `skill@knowledge-architect-review@review-axes`.\n",
            std::fs::read_to_string(sandbox.path("README.md")).expect("the README")
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["show", "skill@knowledge-architect-review"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("name: knowledge-architect-review"), "{out}");
    let (out, err, code) = sandbox.run(&["show", "skill@knowledge-architect-review@review-axes"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("`##review-axes`"), "{out}");
    assert!(!out.contains("## 2."), "a section stops at the next: {out}");
    assert!(out.contains("README.md:"), "{out}");
}

/// The claim, per `design@model@section-homes-carry-slugs`: a project skill
/// with a level-two heading that carries no slug fails the check, and the finding names the
/// repair. Mutation checked: the finding's action replaced by an empty one fails the assertion.
#[test]
fn an_unslugged_heading_of_a_project_skill_is_reported_with_its_repair() {
    let sandbox = harnessed("unslugged-skill");
    sandbox.write(
        ".claude/skills/tiny-own/SKILL.md",
        "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n\n## A section\n",
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("the level-2 heading \"A section\""), "{out}");
    assert!(out.contains("end it with its slug"), "{out}");
}

/// The claim: a walk row that skips the installer's namespace leaves `check` and `commits` judging
/// one tree alike, both reading the installed copies for definitions. Mutation checked: `read_tree`
/// fetching no installed blob a walk row skips makes `commits` report the primer's section missing.
#[test]
fn a_skipped_installed_namespace_defines_alike_under_check_and_commits() {
    let history = History::new("skipped-installed");
    tiny_project_serving_claude(&history);
    history.write(
        "knowledge-architect.toml",
        "[project]\nname = \"tiny\"\ncomponents = []\n\n\
         [walk]\nskip-dirs = [\".claude/knowledge-architect\"]\nskip-files = []\nexclude = []\n\n\
         [agents]\nharness = [\"claude\"]\n",
    );
    let base = history.commit("The project is created\n");
    history.write(
        "docs/rejected.md",
        "# tiny — rejected designs\n\nNothing has lost yet; see `primer@room-to-judge`.\n",
    );
    history.commit("Cite a section of the primer\n");
    let (out, err, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: `show` prints a section of the primer, not the whole primer, and lists the
/// references to that section only, not to a slug of the same id under another owner. Mutation
/// checked: printing whole every entity with no owner prints the primer's next section; listing
/// inbound references by kind and id alone lists the other skill's citation.
#[test]
fn show_prints_one_primer_section_and_its_own_references() {
    let sandbox = harnessed("show-primer");
    sandbox.write(
        ".claude/skills/tiny-a/SKILL.md",
        "---\nname: tiny-a\n---\n# A\n\n## Room to judge `##room-to-judge`\n",
    );
    sandbox.write(
        ".claude/skills/tiny-b/SKILL.md",
        "---\nname: tiny-b\n---\n# B\n\n## Room to judge `##room-to-judge`\n",
    );
    sandbox.write(
        "README.md",
        &format!(
            "{}\nSee `primer@room-to-judge` and `skill@tiny-a@room-to-judge`.\n\n\
             And `skill@tiny-b@room-to-judge`.\n",
            std::fs::read_to_string(sandbox.path("README.md")).expect("the README")
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["show", "primer@room-to-judge"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("`##room-to-judge`"), "{out}");
    assert!(
        !out.contains("`##intent-and-claims`"),
        "a section stops at the next: {out}"
    );
    let (out, err, code) = sandbox.run(&["show", "skill@tiny-a@room-to-judge"]);
    assert_eq!(code, 0, "{out}{err}");
    let cited: Vec<&str> = out.lines().filter(|l| l.contains("README.md:")).collect();
    assert_eq!(cited.len(), 1, "{out}");
}

/// The claim: a commit message naming a skill by its bare name is a finding, judged against the
/// commit's own tree and its parent's, so a project skill the commit adds is reported in its
/// message, and so is one it deletes; the message citing the skill as a reference passes.
/// Mutations checked: the bare-name arm left out of the lints part makes the planted message pass;
/// the parent tree's lints dropped makes the deleting commit's message pass.
#[test]
fn a_message_naming_a_skill_its_commit_adds_by_its_bare_name_is_a_finding() {
    let history = History::new("commit-bare-skill");
    tiny_project_serving_claude(&history);
    let base = history.commit("The project is created\n");
    history.write(
        ".claude/skills/tiny-own/SKILL.md",
        "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n",
    );
    let sha = history.commit("A skill arrives\n\nIt adds `tiny-own`.\n");
    let cited = history.commit("A subject line\n\nIt cites `skill@tiny-own`.\n");
    history.remove(".claude/skills/tiny-own/SKILL.md");
    let gone = history.commit("A skill leaves\n\nIt deletes `tiny-own`.\n");
    let (out, err, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains(&format!("commit {gone}:3")), "{out}");
    assert!(
        out.contains(&format!("commit {sha}:3"))
            && out.contains(
                "`tiny-own` is written in backticks without its kind, and names `skill@tiny-own`"
            )
            && out.contains("write `skill@tiny-own`"),
        "{out}"
    );
    assert!(!out.contains(&format!("commit {cited}:")), "{out}");
}

/// The claim: the bare-name lint reports under the `claude` harness and nothing under
/// `harness = []`, where no skill is an entity. Mutation checked: the skills' definitions taken
/// whatever the harness makes the unharnessed copy report the span.
#[test]
fn a_bare_skill_name_is_silent_under_no_harness() {
    let plant = |sandbox: &Sandbox| {
        sandbox.write(
            ".claude/skills/tiny-own/SKILL.md",
            "---\nname: tiny-own\ndescription: a project skill\n---\n# Own\n",
        );
        sandbox.write(
            "README.md",
            &format!(
                "{}\nRun `tiny-own`.\n",
                std::fs::read_to_string(sandbox.path("README.md")).expect("the README")
            ),
        );
        sandbox.stage();
    };
    let harnessed = harnessed("bare-skill-harnessed");
    plant(&harnessed);
    let (out, err, code) = harnessed.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(
            "`tiny-own` is written in backticks without its kind, and names `skill@tiny-own`"
        ),
        "{out}"
    );
    let bare = Sandbox::new("bare-skill-unharnessed", "minimal");
    plant(&bare);
    let (out, err, code) = bare.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a commit made through `Sandbox::git` carries the sandbox's identity, not the
/// machine's, so no test's git command depends on the identity of the machine it runs on.
#[test]
fn a_sandbox_commit_carries_the_sandbox_identity() {
    let sandbox = Sandbox::new("sandbox-identity", "core");
    sandbox.git(&["commit", "-qm", "identity"]);
    let out = Command::new("git")
        .args(["log", "-1", "--format=%an <%ae> %cn <%ce>"])
        .current_dir(&sandbox.dir)
        .output()
        .expect("git runs");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "fixture <fixture@example.invalid> fixture <fixture@example.invalid>"
    );
}

/// Commit what the sandbox holds, with the identity `Sandbox::git_command` gives.
fn commit_all(sandbox: &Sandbox, subject: &str) {
    sandbox.stage();
    sandbox.git(&["commit", "-qm", subject]);
}

/// The line of a report that opens with `prefix`, or `None`.
fn line_of<'a>(out: &'a str, prefix: &str) -> Option<&'a str> {
    out.lines().find(|l| l.starts_with(prefix))
}

/// The claim: `check --staged` judges the tree git's index would commit and nothing of the
/// working tree, in both directions, and plain `check` judges the working tree and prints no
/// `tree:` line. With nothing staged it says it judged HEAD's tree. Per
/// `design@check@staged-tree-source`.
#[test]
fn check_staged_judges_the_index_and_not_the_working_tree() {
    let sandbox = Sandbox::new("staged-verdict", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let dangling = format!("{readme}\nIt leans on `design@dirhome@no-such-entry` too.\n");

    // A dangling reference staged, and the working tree restored: the index fails alone.
    sandbox.write("README.md", &dangling);
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &readme);
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the working tree passes: {out}{stderr}");
    assert_eq!(
        line_of(&out, "tree:"),
        None,
        "plain `check` names no tree: {out}"
    );
    let (out, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "the staged tree fails: {out}{stderr}");
    assert!(out.contains("no-such-entry"), "{out}");
    assert_eq!(line_of(&out, "tree:"), Some("tree: staged"), "{out}");

    // The reverse: the index holds HEAD's README, the working tree the dangling one.
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &dangling);
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "the working tree fails: {out}");
    let (out, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 0, "the staged tree passes: {out}{stderr}");
    assert_eq!(
        line_of(&out, "tree:"),
        Some("tree: staged (nothing staged: the tree of HEAD)"),
        "nothing is staged, and the run says so: {out}"
    );
}

/// The claim: `check --staged` run as a pre-commit hook judges the index the commit records, which
/// git names by `GIT_INDEX_FILE`: `.git/index` for a commit of what is staged, a lock file of its
/// own for `commit -a` and for `commit <paths>`, which leave `.git/index` holding what was staged
/// before; and the same in a linked worktree, whose hook git also gives `GIT_DIR`. Per
/// `design@git@index-file-variable-kept`; the forms of `git commit` a hook is covered for are those
/// this test runs.
#[test]
fn check_staged_as_a_pre_commit_hook_judges_the_index_the_commit_records() {
    let sandbox = Sandbox::new("staged-hook", "dirhome");
    commit_all(&sandbox, "the base");
    let hooks = sandbox.path("hooks");
    std::fs::create_dir_all(&hooks).expect("the hooks directory");
    let hook = hooks.join("pre-commit");
    std::fs::write(
        &hook,
        format!("#!/bin/sh\nexec '{}' check --staged\n", klarch().display()),
    )
    .expect("the hook");
    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`, and git runs a script there without one.
    let make_executable = |_script: &Path| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(_script, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
    };
    make_executable(&hook);
    // The hooks directory is named on the command line, so a machine's own `core.hooksPath`
    // decides nothing here. It lies outside the walk only once ignored; it is ignored before
    // the hook runs, as an untracked file the walk would read.
    std::fs::write(sandbox.path(".git/info/exclude"), "hooks/\n").expect("the exclude file");
    let hooks_path = format!("core.hooksPath={}", hooks.display());
    let commit_in = |dir: &Path, args: &[&str]| {
        let mut all = vec!["-c", hooks_path.as_str(), "commit", "-q"];
        all.extend_from_slice(args);
        let out = sandbox
            .git_command(&all)
            .current_dir(dir)
            .output()
            .expect("git runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    };
    let commit = |args: &[&str]| commit_in(&sandbox.dir, args);
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let dangling = format!("{readme}\nIt leans on `design@dirhome@no-such-entry` too.\n");

    // A plain commit of a staged dangling reference: the hook reads `.git/index`.
    sandbox.write("README.md", &dangling);
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged"]);
    assert!(!passed, "the hook refuses the staged tree: {out}");
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit -a` of a sound working tree over that index: the hook reads the lock file, which
    // holds the working tree's README, so the commit is made.
    sandbox.write("README.md", &format!("{readme}\nOne more sentence.\n"));
    let (passed, out) = commit(&["-a", "-m", "sound"]);
    assert!(
        passed,
        "the hook passes the tree `commit -a` records: {out}"
    );

    // `commit -a` of a dangling reference over a sound index: `.git/index` passes, and the hook
    // must refuse the tree the commit records all the same.
    sandbox.write("README.md", &dangling);
    let (passed, out) = commit(&["-a", "-m", "unstaged"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit -a` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit <paths>` reads a lock file of its own too: the dangling README named, refused;
    // a sound one named, over the same index, passed.
    let (passed, out) = commit(&["-m", "named", "README.md"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit <paths>` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");
    sandbox.write("README.md", &format!("{readme}\nA named sentence.\n"));
    let (passed, out) = commit(&["-m", "named", "README.md"]);
    assert!(
        passed,
        "the hook passes the tree `commit <paths>` records: {out}"
    );

    // A plain commit of a sound staged README passes.
    sandbox.write("README.md", &format!("{readme}\nA staged sentence.\n"));
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged, sound"]);
    assert!(passed, "the hook passes the staged tree: {out}");

    // The variants the goal admits beside `-m` and `-q`: a message from `-F`, one from the
    // editor, a run without `-q`, and `--` before the paths, each refused over a failing tree
    // and passed over a sound one.
    let message = hooks.join("message.txt");
    std::fs::write(&message, "from a file\n").expect("the message file");
    let editor = hooks.join("editor.sh");
    std::fs::write(&editor, "#!/bin/sh\necho 'from the editor' > \"$1\"\n").expect("the editor");
    make_executable(&editor);
    // Git runs the editor through a shell, which reads a `\` as an escape, on Windows too.
    let editor = editor
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    let loud = |args: &[&str]| {
        let mut all = vec!["-c", hooks_path.as_str(), "commit"];
        all.extend_from_slice(args);
        let out = sandbox
            .git_command(&all)
            .env("GIT_EDITOR", &editor)
            .output()
            .expect("git runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    };
    let message_path = message.to_string_lossy().into_owned();
    let variants: [&[&str]; 4] = [
        &["-F", &message_path],
        &[],
        &["-m", "loud"],
        &["-m", "separated", "--", "README.md"],
    ];
    for (n, variant) in variants.iter().enumerate() {
        let named = variant.contains(&"--");
        sandbox.write("README.md", &dangling);
        if !named {
            sandbox.git(&["add", "README.md"]);
        }
        let (passed, out) = loud(variant);
        assert!(!passed, "{variant:?} refuses a failing tree: {out}");
        assert!(out.contains("no-such-entry"), "{out}");
        sandbox.write("README.md", &format!("{readme}\nVariant sentence {n}.\n"));
        if !named {
            sandbox.git(&["add", "README.md"]);
        }
        let (passed, out) = loud(variant);
        assert!(passed, "{variant:?} passes a sound tree: {out}");
    }

    // A linked worktree, whose hook git also gives `GIT_DIR`: each form refuses a failing tree
    // and passes a sound one.
    let linked = sandbox.outside("linked");
    sandbox.git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        &linked.to_string_lossy(),
    ]);
    let readme_at = linked.join("README.md");
    let stage = |dir: &Path| {
        let out = sandbox
            .git_command(&["add", "README.md"])
            .current_dir(dir)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    for (n, form) in [&["-a"][..], &["--", "README.md"][..], &[][..]]
        .iter()
        .enumerate()
    {
        let run = |subject: &str| {
            let mut args = vec!["-m", subject];
            args.extend_from_slice(form);
            commit_in(&linked, &args)
        };
        std::fs::write(&readme_at, &dangling).expect("the linked README");
        if form.is_empty() {
            stage(&linked);
        }
        let (passed, out) = run("linked, failing");
        assert!(!passed, "{form:?} in a linked worktree refuses: {out}");
        assert!(out.contains("no-such-entry"), "{out}");
        std::fs::write(&readme_at, format!("{readme}\nLinked sentence {n}.\n"))
            .expect("the linked README");
        if form.is_empty() {
            stage(&linked);
        }
        let (passed, out) = run("linked, sound");
        assert!(passed, "{form:?} in a linked worktree passes: {out}");
    }
}

/// The claim: a `GIT_DIR` naming another repository in the caller's environment changes nothing:
/// the checker asks git about the repository the project's directory lies in. Per
/// `design@git@repository-variables-dropped`.
#[test]
fn a_git_dir_in_the_environment_does_not_redirect_the_walk() {
    let sandbox = Sandbox::new("git-dir-env", "dirhome");
    let other = sandbox.outside("other");
    std::fs::create_dir_all(&other).expect("the other directory");
    for args in [&["init", "-q"][..], &["add", "f"][..]] {
        if args[0] == "add" {
            std::fs::write(other.join("f"), "x\n").expect("a file of the other repository");
        }
        let out = Command::new("git")
            .args(args)
            .current_dir(&other)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "the project passes: {out}{stderr}");
    for variable in ["GIT_DIR", "GIT_COMMON_DIR"] {
        let (out, stderr, code) =
            run_with_env(&sandbox.dir, &["check"], &[(variable, &other.join(".git"))]);
        assert_eq!(
            code, 0,
            "{variable} names another repository: {out}{stderr}"
        );
    }
    let (out, stderr, code) = run_with_env(&sandbox.dir, &["check"], &[("GIT_WORK_TREE", &other)]);
    assert_eq!(code, 0, "GIT_WORK_TREE names another tree: {out}{stderr}");
}

/// The claim: a required document missing at the root Component names the one repair that
/// applies, creating it: the root is no member of `[project] components`, so the repair a listed
/// Component's finding names, to stop listing it, cannot be carried out there.
#[test]
fn a_root_missing_a_required_document_is_told_only_to_create_it() {
    let sandbox = Sandbox::new("root-readme", "dirhome");
    std::fs::remove_file(sandbox.path("README.md")).expect("the root README");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let at = out
        .lines()
        .position(|l| l.starts_with("README.md  "))
        .unwrap_or_else(|| panic!("a finding on README.md: {out}"));
    let repair = out.lines().nth(at + 1).expect("the repair line");
    assert!(repair.contains("create it"), "{repair}");
    assert!(!repair.contains("stop listing"), "{repair}");
}

/// The claim, per `design@model@escape-anchor-elsewhere`: an escape whose target is a plan document is told
/// the plan document's own form, never a `path` the next run refuses; and a path opening with `..`
/// is read from its document first, so the form names the file its writer meant.
#[test]
fn an_escape_resolving_here_names_a_form_the_next_run_accepts() {
    let sandbox = Sandbox::new("escape-forms", "dirhome");
    let cases = [
        (
            "docs/plans/milestones/a-milestone/",
            "`milestone@plans@a-milestone`",
        ),
        (
            "docs/plans/milestones/a-milestone/README.md",
            "`milestone@plans@a-milestone`",
        ),
        (
            "docs/plans/milestones/a-milestone/a-step/README.md",
            "`spec@a-milestone@a-step`",
        ),
        (
            "docs/plans/milestones/a-milestone/harvested/a-landed-step/README.md",
            "`milestone@plans@a-milestone`",
        ),
        ("docs/plans/specs/a-spec/README.md", "`spec@plans@a-spec`"),
        ("../README.md", "`path@dirhome@README.md`"),
    ];
    let text: String = cases
        .iter()
        .map(|(path, _)| format!("See `path@elsewhere@{path}`.\n\n"))
        .collect();
    sandbox.write("docs/probe.md", &format!("# Probe\n\n{text}"));
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    for (path, form) in cases {
        let line = out
            .lines()
            .find(|l| l.contains(&format!("`path@elsewhere@{path}`")))
            .unwrap_or_else(|| panic!("a finding on {path}: {out}"));
        assert!(line.contains(form), "{path}: {line}");
    }
}

/// The claim: `check --staged` compares the staged installed files against the shipped set, as
/// `check` does on disk, and prints the `checker source:` line `check` prints.
#[test]
fn check_staged_compares_the_staged_installed_files_and_names_the_checker_source() {
    let sandbox = Sandbox::new("staged-installed", "dirhome");
    sandbox.serve_claude();
    let (out, stderr, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{stderr}");
    commit_all(&sandbox, "the base, installed");
    let primer = ".claude/knowledge-architect/PRIMER.md";
    let shipped = std::fs::read_to_string(sandbox.path(primer)).expect("the primer");
    sandbox.write(
        primer,
        &format!("{shipped}\nA line the version does not ship.\n"),
    );
    sandbox.git(&["add", primer]);
    sandbox.write(primer, &shipped);

    let (plain, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(
        code, 0,
        "the working copy is the shipped one: {plain}{stderr}"
    );
    let (staged, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "the staged copy is not: {staged}{stderr}");
    // The one finding is the staged primer's: every other installed file is staged as shipped.
    assert!(staged.contains("FAILED: 1 finding above"), "{staged}");
    assert!(!staged.contains("phase 2:"), "{staged}");
    assert!(
        staged.contains(&format!("{primer}  this installed file differs")),
        "{staged}"
    );
    let checker = line_of(&plain, "checker source:");
    assert!(checker.is_some(), "{plain}");
    assert_eq!(line_of(&staged, "checker source:"), checker, "{staged}");
}

/// The claim, per `design@check@staged-check-semantics`: `check --staged` compares every staged
/// installed file, a workflow script that a walk row skips included, as `check` compares it on
/// disk. Mutation checked: `read_tree` reading under the index only the installed files whose
/// name ends in `.md` reports each shipped workflow as differing.
#[test]
fn check_staged_compares_an_installed_file_a_walk_row_skips() {
    let sandbox = harnessed("staged-skipped-installed");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    // Asserted, since a row missed by the replacement leaves this test the existing staged one,
    // which the mutation survives.
    assert_eq!(
        manifest.matches("skip-dirs = [\"build\"]").count(),
        1,
        "{manifest}"
    );
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-dirs = [\"build\"]",
            "skip-dirs = [\"build\", \".claude/workflows\"]",
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 0, "{out}{err}");
    let (workflow, shipped) = knowledge_architect_agent_skills::FILES
        .iter()
        .find(|(path, _)| path.starts_with(".claude/workflows/"))
        .expect("this version ships a workflow");
    sandbox.write(workflow, &format!("{shipped}\n// an edit\n"));
    sandbox.git(&["add", workflow]);
    let (out, err, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("FAILED: 1 finding above"), "{out}");
    assert!(
        out.contains(&format!("{workflow}  this installed file differs")),
        "{out}"
    );
}

/// The claim: a symbolic link in the installer's namespace that a `skip-files` row keeps is
/// still judged by the installed-file check, which reads the namespace whatever the walk rows
/// say: the row silences the link's own finding and no other. Ownership is decided by the name,
/// per `design@check@owned-namespace-check`, and the installed files are outside the walk, so no
/// walk row governs them, per `design@check@installed-files-outside-the-walk`. Mutation checked: `from_listing`
/// leaving a link out of `installed` at the owned test makes the stray pass.
#[test]
fn a_link_in_the_installers_namespace_a_skip_row_keeps_is_still_judged() {
    let sandbox = harnessed("owned-link");
    let link = ".claude/agents/knowledge-architect-linked.md";
    link_file("../../notes/a.md", sandbox.path(link));
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"{link}\", \"notes/generated.md\"]"),
        ),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!out.contains("is a symlink"), "{out}");
    assert!(out.contains("FAILED: 1 finding above"), "{out}");
    assert!(
        out.contains(&format!(
            "{link}  this file sits in the installer's namespace"
        )),
        "{out}"
    );
}

/// The claim: `check --fix` removes the skill directory its deletion of an unshipped skill left
/// empty, as the install does. Mutation checked: `apply` not calling `remove_empty_owned_dirs`
/// leaves the directory.
#[test]
fn check_fix_removes_the_skill_directory_its_deletion_empties() {
    let sandbox = harnessed("fix-empty-skill");
    let stray = ".claude/skills/knowledge-architect-retired/SKILL.md";
    sandbox.write(stray, "a skill an older version shipped\n");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains(&format!("fixed: removed {stray} (installed)")),
        "{out}"
    );
    assert!(!sandbox
        .path(".claude/skills/knowledge-architect-retired")
        .exists());
}

/// The claim: `check --staged` reads a staged file outside the walk whose bytes are not UTF-8 as
/// `check` reads it on disk, binary, and so judges it no differently. Mutation checked: `read_tree`
/// keeping no state for a blob that does not decode reports the file as unreadable.
#[test]
fn check_staged_reads_a_staged_binary_file_as_check_does() {
    let sandbox = Sandbox::new("staged-binary", "minimal");
    std::fs::write(
        sandbox.path("notes/img.png"),
        b"\x89PNG\r\n\x1a\n\0\0\xff\xfe",
    )
    .expect("a binary file");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: an index holding an unmerged path is refused with exit 2, naming the path once.
#[test]
fn check_staged_refuses_an_unmerged_index() {
    let sandbox = Sandbox::new("staged-unmerged", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    let base = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let base = String::from_utf8_lossy(&base.stdout).trim().to_string();
    sandbox.git(&["checkout", "-qb", "side"]);
    sandbox.write("README.md", &format!("{readme}\nSide.\n"));
    commit_all(&sandbox, "side");
    sandbox.git(&["checkout", "-q", &base]);
    sandbox.write("README.md", &format!("{readme}\nMain.\n"));
    commit_all(&sandbox, "main");
    // The merge conflicts and exits 1; the index it leaves is the subject. It runs through
    // `git_command`, which gives it the sandbox's identity, and its output is kept for the
    // assertion below.
    let merge = sandbox
        .git_command(&["merge", "-q", "side"])
        .output()
        .expect("git runs");
    let unmerged = Command::new("git")
        .args(["ls-files", "-u"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    assert!(
        !unmerged.stdout.is_empty(),
        "the merge left no unmerged path: exit {:?}, {}{}",
        merge.status.code(),
        String::from_utf8_lossy(&merge.stdout),
        String::from_utf8_lossy(&merge.stderr)
    );
    let (out, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("the index holds unmerged paths: README.md\n")
            || stderr
                .trim_end()
                .ends_with("the index holds unmerged paths: README.md"),
        "{stderr}"
    );
}

/// The claim: `check --staged` reports a file git both tracks and ignores, as `check` does,
/// since the question is about the index.
#[test]
fn check_staged_reports_a_tracked_file_the_ignore_rules_cover() {
    let sandbox = Sandbox::new("staged-tracked-ignored", "dirhome");
    // Staged first, then covered: the add finds the file already in the index.
    sandbox.write("notes.txt", "kept\n");
    sandbox.stage();
    sandbox.write(".gitignore", "notes.txt\n");
    sandbox.git(&["add", ".gitignore"]);
    let (plain, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{plain}");
    let (staged, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{staged}");
    assert!(staged.contains("notes.txt"), "{staged}");
    let finding = |out: &str| {
        out.lines()
            .find(|l| l.starts_with("notes.txt"))
            .map(str::to_string)
    };
    assert_eq!(finding(&staged), finding(&plain), "{plain}\n{staged}");
}

/// Every file of the sandbox but git's own, with its bytes.
fn working_files(sandbox: &Sandbox) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(dir: &Path, root: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("a directory") {
            let path = entry.expect("an entry").path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .expect("under the root")
                    .to_path_buf();
                out.insert(rel, std::fs::read(&path).expect("a file"));
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(&sandbox.path(""), &sandbox.path(""), &mut out);
    out
}

/// What `git ls-files -s` lists in the sandbox, one entry per line.
fn index_lines(sandbox: &Sandbox) -> Vec<String> {
    let out = Command::new("git")
        .args(["ls-files", "-s"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The lines of `after` that `before` does not hold.
fn changed_lines(before: &[String], after: &[String]) -> Vec<String> {
    after
        .iter()
        .filter(|l| !before.contains(l))
        .cloned()
        .collect()
}

const STAGED_ENTRY: &str = "---\nkind: todo\n---\n# An entry staged for this commit\n\n## Summary\n\nStaged.\n\n## Details\n\n### What\n\nStaged.\n\n### Why it matters\n\nIt is.\n\n### What would close it\n\nA commit.\n";
const WORKING_ENTRY: &str = "---\nkind: todo\n---\n# An entry left for a later commit\n\n## Summary\n\nUnstaged.\n\n## Details\n\n### What\n\nUnstaged.\n\n### Why it matters\n\nIt is.\n\n### What would close it\n\nA later commit.\n";

/// The claim: `index --staged` names each generated file whose working copy is out of date for
/// the working tree, with the command that rewrites it, and names no other. The case named is an
/// entry removed with `git rm`, after which the working copy of the register's index still lists
/// it; the case not named is the partial commit the command serves, where the working copy holds
/// the working tree's rows and the staged file the staged tree's.
#[test]
fn index_staged_names_a_working_copy_out_of_date_for_the_working_tree() {
    let sandbox = Sandbox::new("index-staged-stale", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.git(&["rm", "-q", "docs/open-issues/an-ungrouped-entry.md"]);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let line = out
        .lines()
        .find(|l| l.starts_with("docs/open-issues/index.md") && l.contains("working copy"))
        .unwrap_or_else(|| panic!("a line on the working copy: {out}"));
    assert!(line.contains("index` rewrites it"), "{line}");
    assert_eq!(
        out.lines().filter(|l| l.contains("working copy")).count(),
        1,
        "no other file is named: {out}"
    );
    // After `index`, the working copy matches, and a second run names nothing.
    let (out, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("working copy"), "{out}");

    // A partial commit: one new entry staged, another left in the working tree, whose index
    // lists both. The working copy is current for the working tree, so nothing is named.
    commit_all(&sandbox, "the entry leaves");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let (out, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{out}{stderr}");
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.lines().any(|l| l.ends_with(" staged")), "{out}");
    assert!(!out.contains("working copy"), "a partial commit: {out}");

    // A working copy that cannot be read is out of date as well.
    std::fs::remove_file(sandbox.path("docs/plans/specs/index.md")).expect("the specs index");
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("docs/plans/specs/index.md") && l.contains("working copy")),
        "a deleted copy: {out}"
    );
}

/// The claim of `design@check@index-staged-write`: `index --staged` changes exactly the staged entries of
/// the generated files whose staged bytes differ, a missing one included, and no working-tree
/// file. After it the staged tree passes, while the working tree still needs its own index.
#[test]
fn index_staged_stages_the_generated_files_and_touches_no_working_file() {
    let sandbox = Sandbox::new("index-staged", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    // The specs index leaves the index, so it is a missing generated file of the staged tree.
    sandbox.git(&["rm", "-q", "--cached", "docs/plans/specs/index.md"]);
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "the staged tree needs its index: {out}");

    let files_before = working_files(&sandbox);
    let index_before = index_lines(&sandbox);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("docs/open-issues/index.md ") && l.ends_with(" staged")),
        "{out}"
    );
    let changed: Vec<String> = changed_lines(&index_before, &index_lines(&sandbox))
        .into_iter()
        .map(|l| l.split('\t').nth(1).unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        changed,
        vec![
            "docs/open-issues/index.md".to_string(),
            "docs/plans/specs/index.md".to_string()
        ],
        "exactly the generated files whose staged bytes differed"
    );
    assert_eq!(
        working_files(&sandbox),
        files_before,
        "no working-tree file changes"
    );
    let (out, stderr, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 0, "the staged tree passes: {out}{stderr}");
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        !out.lines().any(|l| l.ends_with(" staged")),
        "a second run stages nothing: {out}"
    );
}

/// The repair each finding on a missing index names, under each tree a run judges.
fn index_repairs(out: &str) -> Vec<&str> {
    out.lines()
        .skip_while(|l| !l.starts_with("docs/open-issues/index.md"))
        .filter(|l| l.trim_start().starts_with('→'))
        .take(2)
        .collect()
}

/// The claim, per `design@check@finding-names-the-repair`: the two findings on a missing
/// generated index, the `generated` family's and the `registers` family's, name the one command
/// that writes it into the tree the run judges: `index --staged` under `check --staged`, which
/// then passes, and `index` under `check` and under `commits`, whose repair is a history edit
/// running it.
#[test]
fn a_missing_index_names_the_command_that_writes_the_tree_judged() {
    let sandbox = Sandbox::new("index-repair-per-tree", "dirhome");
    commit_all(&sandbox, "the base");

    sandbox.git(&["rm", "-q", "--cached", "docs/open-issues/index.md"]);
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{out}");
    let repairs = index_repairs(&out);
    assert_eq!(repairs.len(), 2, "{out}");
    for repair in &repairs {
        assert!(repair.ends_with(" index --staged`"), "{out}");
    }
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(
        code, 0,
        "the repair it named repairs the staged tree: {out}"
    );

    // Gone from both trees: the `registers` family reads git's listing, so it reports no missing
    // index while git still lists the file, and the two findings read below need both families.
    sandbox.git(&["rm", "-q", "docs/open-issues/index.md"]);
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    let repairs = index_repairs(&out);
    assert_eq!(repairs.len(), 2, "{out}");
    for repair in &repairs {
        assert!(repair.ends_with(" index`"), "{out}");
    }

    commit_all(&sandbox, "the index leaves");
    let (out, _, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}");
    let repairs: Vec<&str> = out
        .lines()
        .skip_while(|l| !l.contains("docs/open-issues/index.md"))
        .filter(|l| l.trim_start().starts_with('→'))
        .take(2)
        .collect();
    assert_eq!(repairs.len(), 2, "{out}");
    for repair in &repairs {
        assert!(repair.ends_with(" index`"), "{out}");
    }
}

/// The claim: an index deleted from the working tree alone, which git still lists, is reported
/// as missing, not as a file that cannot be read as UTF-8 text: the working tree's read tells an
/// absent file from one that does not decode, since the listing holds both.
#[test]
fn an_index_deleted_from_the_working_tree_alone_is_missing() {
    let sandbox = Sandbox::new("index-deleted-unstaged", "dirhome");
    commit_all(&sandbox, "the base");
    std::fs::remove_file(sandbox.path("docs/open-issues/index.md")).expect("the index removed");
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("docs/open-issues/index.md  the generated file is missing"),
        "{out}"
    );
    assert!(!out.contains("cannot be read as UTF-8 text"), "{out}");
}

/// Whether `out` reports exactly one finding, the one on a register's options that are not
/// UTF-8, naming the re-encoding as its repair.
fn only_the_options_not_utf8(out: &str) -> bool {
    out.contains("docs/open-issues/register.toml  the issue register's options are not UTF-8 text")
        && out.contains("→ re-encode the file as UTF-8")
        && out.contains("FAILED: 1 finding above")
}

/// The claim: a `register.toml` whose bytes are not UTF-8 is one finding naming the
/// re-encoding, under `check`, `check --staged`, with the file skipped by a walk row so the
/// snapshot reads it apart from the walk, and `commits`; its group directory is not reported as
/// undeclared, since what the file declares is unknown.
#[test]
fn a_register_s_options_that_are_not_utf8_are_one_finding_in_every_reader() {
    let sandbox = Sandbox::new("options-not-utf8", "dirhome");
    commit_all(&sandbox, "the base");
    std::fs::write(
        sandbox.path("docs/open-issues/register.toml"),
        b"# caf\xe9\ngroups = [\"housekeeping\"]\n",
    )
    .expect("the options written");
    let (out, _, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}");
    assert!(only_the_options_not_utf8(&out), "{out}");

    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{out}");
    assert!(only_the_options_not_utf8(&out), "{out}");

    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replacen(
            "skip-files = []",
            "skip-files = [\"docs/open-issues/register.toml\"]",
            1,
        ),
    );
    sandbox.stage();
    let (out, _, code) = sandbox.run(&["check", "--staged"]);
    assert_eq!(code, 1, "{out}");
    assert!(only_the_options_not_utf8(&out), "a skipped file: {out}");

    commit_all(&sandbox, "the options are not UTF-8");
    let (out, _, code) = sandbox.run(&["commits", "HEAD~1..HEAD"]);
    assert_eq!(code, 1, "{out}");
    assert!(only_the_options_not_utf8(&out), "{out}");
}

/// `design@check@index-staged-write`: `index --staged` writes nothing, exit 2, when phases 1 to 3 of the staged tree find
/// anything, and when git's index lock is held.
#[test]
fn index_staged_refuses_with_the_index_unchanged() {
    let sandbox = Sandbox::new("index-staged-refused", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);

    let lock = sandbox.path(".git/index.lock");
    std::fs::write(&lock, "").expect("a held lock");
    let before = index_lines(&sandbox);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("Nothing was staged.\n       repair what the reason names, and run again"),
        "{stderr}"
    );
    assert!(
        !stderr.contains(".."),
        "one period after git's reason: {stderr}"
    );
    std::fs::remove_file(&lock).expect("the lock released");
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");

    // A gitlink staged in the index stops the staged tree in phase 2, per
    // `design@model@links-are-no-documents`.
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{head},docs/sub"),
    ]);
    let before = index_lines(&sandbox);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("the staged model is incomplete"),
        "{stderr}"
    );
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");
}

/// The claim: `check --fix` runs where the staged tree and the working tree need the
/// same generated files, though the index differs from HEAD.
#[test]
fn fix_runs_where_both_trees_need_the_same_generated_files() {
    let sandbox = Sandbox::new("fix-same", "dirhome");
    commit_all(&sandbox, "the base");
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    sandbox.write("README.md", &format!("{readme}\nStaged.\n"));
    sandbox.git(&["add", "README.md"]);
    sandbox.write("README.md", &format!("{readme}\nStaged.\n\nNot staged.\n"));
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{stderr}");
}

/// The claim: `check --fix` refuses, exit 2 and nothing written, where the index differs from HEAD
/// and the two trees need different generated files, naming each and both repairs.
#[test]
fn fix_refuses_where_the_two_trees_need_different_generated_files() {
    let sandbox = Sandbox::new("fix-differs", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let before = working_files(&sandbox);
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains(
            "these generated files would differ between the working tree and the staged tree: \
             docs/open-issues/index.md"
        ),
        "{stderr}"
    );
    assert!(stderr.contains("index --staged, then"), "{stderr}");
    assert!(
        stderr.contains("to fix the working tree as a whole"),
        "{stderr}"
    );
    assert_eq!(working_files(&sandbox), before, "nothing is written");
}

/// The claim: with the index equal to HEAD, `check --fix` compares nothing and writes the working
/// tree's generated files as before.
#[test]
fn fix_writes_the_working_trees_files_where_nothing_is_staged() {
    let sandbox = Sandbox::new("fix-unstaged", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("fixed: wrote docs/open-issues/index.md"),
        "{out}"
    );
}

/// The claim: the refusal comes after the installed repairs, per
/// `design@check@fix-before-the-checks`: a run that repaired an installed file and then refuses
/// exits 1 and writes no generated file.
#[test]
fn fix_refuses_after_the_installed_repairs_with_exit_one() {
    let sandbox = Sandbox::new("fix-differs-installed", "dirhome");
    sandbox.serve_claude();
    let (out, stderr, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 0, "{out}{stderr}");
    commit_all(&sandbox, "the base, installed");
    let primer = ".claude/knowledge-architect/PRIMER.md";
    sandbox.write(primer, "A primer the version does not ship.\n");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let index = std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index");
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(
        out.contains(&format!("fixed: wrote {primer} (installed)")),
        "{out}"
    );
    assert!(stderr.contains("would differ"), "{stderr}");
    assert_eq!(
        std::fs::read(sandbox.path("docs/open-issues/index.md")).expect("the index"),
        index,
        "no generated file is written"
    );
}

/// The claim: `--fix` with `--staged` is refused with exit 2 before anything is read: run where no
/// project is, it is clap that answers.
#[test]
fn fix_with_staged_is_refused_before_anything_is_read() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-nowhere-").expect("a scratch directory");
    let (out, stderr, code) = run_in(nowhere.path(), &["check", "--fix", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("cannot be used with"), "{stderr}");
}

/// The claim: `index --staged` refuses, exit 2 with the index unchanged, a generated path the
/// index holds as a gitlink, a symlink or a directory, though a walk row hides the path from the
/// survey: it never writes a generated file's text under another kind of entry, nor replaces the
/// entries under a directory.
#[test]
fn index_staged_refuses_a_destination_staged_as_another_kind_of_entry() {
    let sandbox = Sandbox::new("index-staged-kinds", "dirhome");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replacen(
            "skip-files = []",
            "skip-files = [\"docs/open-issues/index.md\"]",
            1,
        ),
    );
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(sandbox.path(""))
        .output()
        .expect("git runs");
    let head = String::from_utf8_lossy(&head.stdout).trim().to_string();
    for mode in ["160000", "120000"] {
        sandbox.git(&[
            "update-index",
            "--cacheinfo",
            &format!("{mode},{head},docs/open-issues/index.md"),
        ]);
        let before = index_lines(&sandbox);
        let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
        assert_eq!(code, 2, "mode {mode}: {out}{stderr}");
        assert!(
            stderr.contains("is staged as a symlink or a gitlink"),
            "{stderr}"
        );
        assert_eq!(
            index_lines(&sandbox),
            before,
            "mode {mode}: the index is as it was"
        );
    }

    // A directory in the index at the generated path.
    sandbox.git(&["rm", "-q", "-f", "--cached", "docs/open-issues/index.md"]);
    let blob = Command::new("git")
        .args(["hash-object", "-w", "--stdin"])
        .current_dir(sandbox.path(""))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(b"a staged note\n")?;
            child.wait_with_output()
        })
        .expect("a blob");
    let blob = String::from_utf8_lossy(&blob.stdout).trim().to_string();
    sandbox.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("100644,{blob},docs/open-issues/index.md/note.txt"),
    ]);
    let before = index_lines(&sandbox);
    let (out, stderr, code) = sandbox.run(&["index", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("is a directory in the index"), "{stderr}");
    assert_eq!(index_lines(&sandbox), before, "the index is as it was");
}

/// The claim: `check --fix` refuses only for a generated file it would write. With the working
/// tree's index already current, a partial stage makes it write nothing, and the repair the refusal
/// names, `index`, leaves nothing to refuse: `--fix` runs as `check` does.
#[test]
fn fix_refuses_nothing_where_it_would_write_nothing() {
    let sandbox = Sandbox::new("fix-writes-nothing", "dirhome");
    commit_all(&sandbox, "the base");
    sandbox.write("docs/open-issues/staged-entry.md", STAGED_ENTRY);
    sandbox.git(&["add", "docs/open-issues/staged-entry.md"]);
    sandbox.write("docs/open-issues/working-entry.md", WORKING_ENTRY);
    let (out, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("fixed:"), "{out}");
}

/// The claim: in a clone under `core.autocrlf=true`, whose every text file holds CRLF, `check`
/// passes, `check --fix` writes no generated file and refuses nothing, over a partial commit
/// included, and `index --staged` names no working copy out of date, since a generated file that
/// differs by its line endings alone is current at each place that asks. `index` and what
/// `index --staged` stages are asked to write, so they compare bytes: such a file is rewritten, and
/// such a blob staged again. Mutations checked: in `index_working`, the comparison made
/// `is_current(&path, &text)`; in `index_staged`, the filter on the committed text made one of
/// `current`; each caught.
#[test]
fn a_clone_that_converts_line_endings_holds_current_generated_files() {
    let source = Sandbox::new("autocrlf", "dirhome");
    source.git(&["config", "core.autocrlf", "false"]);
    commit_all(&source, "the base");
    let clone = source.outside("clone");
    let to = clone.to_str().expect("a UTF-8 path");
    source.git(&["clone", "-q", "-c", "core.autocrlf=true", ".", to]);
    let index = "docs/open-issues/index.md";
    let text = std::fs::read_to_string(clone.join(index)).expect("the clone's index");
    assert!(text.contains("\r\n"), "the clone converts: {text:?}");

    let (out, stderr, code) = run_in(&clone, &["check"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, stderr, code) = run_in(&clone, &["check", "--fix"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("fixed:"), "{out}");
    let (out, stderr, code) = run_in(&clone, &["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("working copy"), "{out}");

    // A partial commit: the staged tree loses an entry that the working tree keeps, so the two
    // need different indexes, and the one on disk is current for the working tree.
    git(
        &clone,
        &[
            "rm",
            "-q",
            "--cached",
            "docs/open-issues/an-ungrouped-entry.md",
        ],
    );
    let (out, stderr, code) = run_in(&clone, &["check", "--fix"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(!out.contains("fixed:"), "{out}");
    let (out, stderr, code) = run_in(&clone, &["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.lines().any(|l| l.ends_with(" staged")), "{out}");
    assert!(!out.contains("working copy"), "{out}");
    let text_after = std::fs::read_to_string(clone.join(index)).expect("the clone's index");
    assert_eq!(text_after, text, "the working copy is left as it was");

    let (out, stderr, code) = run_in(&clone, &["index"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.starts_with(index) && l.ends_with(" rewritten")),
        "{out}"
    );
    let text_after = std::fs::read_to_string(clone.join(index)).expect("the clone's index");
    assert_eq!(text_after, text.replace("\r\n", "\n"));

    source.write(index, &text);
    source.git(&["add", index]);
    let (out, stderr, code) = source.run(&["check", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    let (out, stderr, code) = source.run(&["index", "--staged"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.starts_with(index) && l.ends_with(" staged")),
        "{out}"
    );
}

/// The manifest of a project that declares a Directory register at a location's own path, each
/// entry carrying one heading register, per `design@model@declarable-directory-register` and
/// `design@model@home-at-the-carrier-path`: the layout a game project keeps its game design in, one
/// subject per directory.
const GAME_MANIFEST: &str = "[project]\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
    components = []\n\n\
    [locations.gdd]\npath = \"game-design\"\nregisters = [\"subject\"]\n\n\
    [registers.subject]\nscope = \"opt-in\"\nshape = \"directory\"\ndir = \".\"\n\
    carries = [\"game-design\"]\n\n\
    [registers.game-design]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\n\n\
    [walk]\nskip-dirs = []\nskip-files = []\n\n\
    [agents]\nharness = []\n";

/// The documents of that project's game design: two subjects, each a README linking its files,
/// whose entries cite each other across subjects.
const GAME_FILES: [(&str, &str); 7] = [
    ("knowledge-architect.toml", GAME_MANIFEST),
    (
        "game-design/README.md",
        "# Game design\n\nOne directory per subject; the listing beside this file is generated.\n",
    ),
    (
        "game-design/close-combat/README.md",
        "# Combat\n\n- [Melee](melee.md)\n- [Ranged](ranged.md)\n",
    ),
    (
        "game-design/close-combat/melee.md",
        "# Melee\n\n### A sword swing takes 400 ms `##sword-swing`\n\n\
         It costs stamina, per `game-design@war-economy@stamina-is-a-currency`.\n",
    ),
    (
        "game-design/close-combat/ranged.md",
        "# Ranged\n\n### Arrows drop with gravity `##arrow-drop`\n\n\
         Slower than `game-design@close-combat@sword-swing`, in the subject `subject@gdd@close-combat`, \
         beside `path@close-combat@melee.md`.\n",
    ),
    (
        "game-design/war-economy/README.md",
        "# Economy\n\n- [Resources](resources.md)\n",
    ),
    (
        "game-design/war-economy/resources.md",
        "# Resources\n\n### Stamina is spent like a currency `##stamina-is-a-currency`\n\n\
         See `game-design@close-combat@arrow-drop`, and every subject in `register@gdd@subject`.\n",
    ),
];

/// A copy of the `core` mock holding that game design, its indexes generated, staged.
fn game_sandbox(tag: &str) -> Sandbox {
    let sandbox = Sandbox::seeded(tag, "core", &GAME_FILES);
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    sandbox
}

/// The claim: a declared Directory register places one anchor per entry directory, named by its
/// basename and carrying what the register's `carries` names at its own directory, so an entry of
/// another subject, the subject as a whole, the home and a file beside the README all resolve,
/// and the home's index lists one row per subject.
#[test]
fn a_declared_directory_register_places_one_anchor_per_entry_carrying_its_registers() {
    let sandbox = game_sandbox("directory-register");
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.ends_with("PASSED: no findings\n"), "{stdout}");

    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for line in [
        "gdd  location  game-design",
        "  subject  game-design/",
        "close-combat  subject  game-design/close-combat",
        "  game-design  game-design/close-combat/",
        "war-economy  subject  game-design/war-economy",
    ] {
        assert!(out.lines().any(|l| l == line), "no line `{line}`:\n{out}");
    }

    let (out, stderr, code) =
        sandbox.run(&["show", "game-design@war-economy@stamina-is-a-currency"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(out.contains("game-design/close-combat/melee.md:5"), "{out}");
    let (out, stderr, code) = sandbox.run(&["show", "subject@gdd@close-combat"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("game-design/close-combat/ranged.md:5"),
        "{out}"
    );

    let index =
        std::fs::read_to_string(sandbox.path("game-design/index.md")).expect("the subjects' index");
    assert!(index.contains("\n2 entries\n"), "{index}");
    assert!(
        index.contains("| close-combat | [Combat](close-combat/README.md) |")
            && index.contains("| war-economy | [Economy](war-economy/README.md) |"),
        "{index}"
    );
}

/// The claim: a declared Directory home holds its README, its index and one directory per entry,
/// each holding a README and no subdirectory or register.toml, as the milestones home does, and
/// each departure is a phase-2 finding naming the register's entry.
#[test]
fn a_declared_directory_home_holds_its_entries_and_nothing_else() {
    let sandbox = game_sandbox("directory-layout");
    sandbox.write("game-design/lore/notes.md", "# Notes\n");
    sandbox.write("game-design/stray.md", "# Stray\n");
    sandbox.write("game-design/close-combat/extra/deep.md", "# Deep\n");
    sandbox.write("game-design/war-economy/register.toml", "groups = []\n");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("phase 2: "), "{stdout}");
    for what in [
        "`game-design/lore` holds no README.md, so it is no subject entry",
        "`game-design/stray.md` sits in game-design/, which holds its README.md, its index.md and \
         one directory per subject entry",
        "`game-design/close-combat/extra` is a subdirectory of a subject entry",
        "a subject entry directory holds no register.toml",
    ] {
        assert!(stdout.contains(what), "no finding `{what}`:\n{stdout}");
    }
}

/// The claim: an entry's name is refused when it reads as another anchor, and of two entries of
/// one name the anchor is decided by the order `design@model@a-placed-name-reads-as-nothing-else`
/// states, a milestone first, then the Directory registers by name, whatever the order of the
/// declarations: AC3 of the discussion that made the shape declarable.
#[test]
fn an_entry_named_like_another_anchor_is_refused_in_a_fixed_order() {
    let sandbox = game_sandbox("directory-names");
    // A second Directory register, declared after `subject` and named before it.
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[locations.world]\npath = \"world\"\nregisters = [\"area\"]\n\n\
         [registers.area]\nscope = \"opt-in\"\nshape = \"directory\"\ncarries = [\"game-design\"]\n\n\
         [walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("world/README.md", "# World\n");
    sandbox.write("world/area/README.md", "# Areas\n");
    sandbox.write("world/area/close-combat/README.md", "# Combat areas\n");
    sandbox.write("world/area/war-economy/README.md", "# Market\n");
    sandbox.write(
        "docs/plans/milestones/war-economy/README.md",
        "# A war-economy milestone\n",
    );
    sandbox.write(
        "game-design/game-design/README.md",
        "# A subject named like a kind\n",
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for what in [
        // `area` sorts before `subject`, so its `close-combat` is the anchor.
        "the subject entry `close-combat` is no anchor: its name is also the name of an entry of `area`",
        // A milestone comes first of all.
        "the area entry `war-economy` is no anchor: its name is also the name of a milestone",
        "the subject entry `game-design` is no anchor: its name is the name of a kind",
    ] {
        assert!(stdout.contains(what), "no finding `{what}`:\n{stdout}");
    }
    assert!(
        !stdout.contains("the area entry `close-combat`")
            && !stdout.contains("the milestone `war-economy`"),
        "{stdout}"
    );
}

/// The claim: an entry's README is the head of what it carries, so a slug there defines nothing
/// and is reported, and the slug moved into a file beside it defines the entry: AC4 of the
/// discussion that made the shape declarable.
#[test]
fn a_slug_in_an_entry_s_readme_defines_nothing() {
    let sandbox = game_sandbox("directory-readme-slug");
    sandbox.write(
        "game-design/close-combat/README.md",
        "# Combat\n\n- [Melee](melee.md)\n- [Ranged](ranged.md)\n\n### Parry `##parry`\n",
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("game-design/close-combat/README.md:6") && stdout.contains("`##parry`"),
        "{stdout}"
    );
}

/// The claim: what an entry carries is named by the entry's own reference, so a `register` or a
/// `path` reference to an entry's directory or README is refused with that reference as the
/// repair, and a path to a file beside the README resolves.
#[test]
fn an_entry_s_directory_is_cited_by_the_entry_and_by_nothing_else() {
    let sandbox = game_sandbox("directory-forms");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `register@close-combat@game-design`, `path@gdd@close-combat/` and \
         `path@close-combat@README.md`.\n",
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("`register@close-combat@game-design` names the entry `close-combat`")
            && stdout.contains("`path@gdd@close-combat/` cites an entry by its path")
            && stdout.contains("`path@close-combat@README.md` cites an entry by its path"),
        "{stdout}"
    );
    assert_eq!(
        stdout
            .matches("cite the entry as `subject@gdd@close-combat`")
            .count()
            + stdout
                .matches("cite it as `subject@gdd@close-combat`")
                .count(),
        3,
        "{stdout}"
    );
}

/// The claim: `commits` judges a message against the entry anchors of its own commit's tree, or
/// of its first parent's: a message naming an entry the commit adds resolves, one naming it from
/// the commit that deletes it resolves against the parent, and one naming it after resolves to
/// nothing: AC5 of the discussion that made the shape declarable.
#[test]
fn commits_reads_the_entry_anchors_of_each_commit_s_own_tree() {
    let history = History::new("directory-commits");
    tiny_project(&history, false);
    let manifest = GAME_MANIFEST.replace("name = \"core-mock\"", "name = \"tiny\"");
    history.write("knowledge-architect.toml", &manifest);
    for (rel, text) in &GAME_FILES[1..] {
        history.write(rel, text);
    }
    let base = history.commit("The project is created\n");
    history.write(
        "game-design/high-magic/README.md",
        "# Magic\n\n- [Spells](spells.md)\n",
    );
    history.write(
        "game-design/high-magic/spells.md",
        "# Spells\n\n### A fireball costs mana `##fireball-cost`\n",
    );
    history.commit(
        "The subject `subject@gdd@high-magic` holds `game-design@high-magic@fireball-cost`\n",
    );
    for rel in [
        "game-design/high-magic/README.md",
        "game-design/high-magic/spells.md",
    ] {
        history.remove(rel);
    }
    history.commit("The subject `subject@gdd@high-magic` leaves, with `game-design@high-magic@fireball-cost`\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let late = history.commit("Nothing names `game-design@high-magic@fireball-cost` any more\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains(&late) && stdout.contains("`game-design@high-magic@fireball-cost`"),
        "{stdout}"
    );
}

/// The claim: an `opt-in` register the project attaches to a Component is carried by that
/// Component at its `docs/<dir>/`, so the same game design sits under the root's docs/ with no
/// location, its subjects cited as entries of the root, and a Component that names it and lacks
/// its home is reported, per `design@model@a-component-carries-what-a-project-attaches`.
#[test]
fn a_component_carries_the_register_a_project_attaches_to_it() {
    let manifest = GAME_MANIFEST
        .replace(
            "[locations.gdd]\npath = \"game-design\"\nregisters = [\"subject\"]\n\n",
            "",
        )
        .replace(
            "dir = \".\"\ncarries = [\"game-design\"]\n",
            "dir = \"game-design\"\ncarries = [\"game-design\"]\ncomponents = [\"core-mock\"]\n",
        );
    assert!(
        manifest.contains("components = [\"core-mock\"]"),
        "{manifest}"
    );
    let files: Vec<(String, String)> = GAME_FILES[1..]
        .iter()
        .map(|(rel, text)| {
            (
                format!("docs/{rel}"),
                text.replace("subject@gdd@", "subject@core-mock@")
                    .replace("register@gdd@", "register@core-mock@"),
            )
        })
        .chain(std::iter::once((
            "knowledge-architect.toml".to_string(),
            manifest,
        )))
        .collect();
    let seeded: Vec<(&str, &str)> = files
        .iter()
        .map(|(rel, text)| (rel.as_str(), text.as_str()))
        .collect();
    let sandbox = Sandbox::seeded("component-attached", "core", &seeded);
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    for line in [
        "  subject  docs/game-design/",
        "close-combat  subject  docs/game-design/close-combat",
    ] {
        assert!(out.lines().any(|l| l == line), "no line `{line}`:\n{out}");
    }
    let (out, stderr, code) = sandbox.run(&["show", "subject@core-mock@close-combat"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.contains("docs/game-design/close-combat/ranged.md:5"),
        "{out}"
    );

    for rel in [
        "README.md",
        "index.md",
        "close-combat/README.md",
        "close-combat/melee.md",
        "close-combat/ranged.md",
        "war-economy/README.md",
        "war-economy/resources.md",
    ] {
        std::fs::remove_file(sandbox.path(&format!("docs/game-design/{rel}"))).expect("a file");
    }
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("the anchor `core-mock` carries no subject directory"),
        "{stdout}"
    );
}

/// The claim: a register at its carrier's own path has no single-file shape, so a file beside the
/// location named like it is an ordinary document of the anchor that holds it, never a second
/// home, for a heading register and for a file register alike, per
/// `design@model@home-at-the-carrier-path`.
#[test]
fn a_register_at_its_carrier_s_path_claims_no_file_beside_it() {
    let manifest = "[project]\nchecker-version = \"fixture\"\nname = \"core-mock\"\n\
        components = []\n\n\
        [locations.rules]\npath = \"rules\"\nregisters = [\"rule\"]\n\n\
        [locations.notes]\npath = \"notes\"\nregisters = [\"note\"]\n\n\
        [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\nlevel = 3\ndir = \".\"\n\n\
        [registers.note]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \".\"\n\n\
        [walk]\nskip-dirs = []\nskip-files = []\n\n[agents]\nharness = []\n";
    let sandbox = Sandbox::seeded(
        "carrier-path-no-file",
        "core",
        &[
            ("knowledge-architect.toml", manifest),
            ("rules/README.md", "# Rules\n\n- [Core](core.md)\n"),
            ("rules/core.md", "# Core\n\n### A rule `##a-rule`\n"),
            ("notes/README.md", "# Notes\n"),
            (
                "rules.md",
                "# About the rules\n\nSee `rule@rules@a-rule`.\n",
            ),
            ("notes.md", "# About the notes\n"),
        ],
    );
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
}

/// The claim: what has no `register` form is refused with the form that names it: a register only
/// entries carry is named by the entry, and a register attached to Components by one of them,
/// under `register` and under a `path` through `*`; and a register at its carrier's own path is
/// named by the repair of an undefined entry as that carrier's own directory.
#[test]
fn a_home_with_no_register_form_is_refused_with_the_form_that_names_it() {
    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[registers.lore]\nscope = \"opt-in\"\nshape = \"file\"\ndir = \"lore\"\n\
         components = [\"core-mock\"]\n\n[walk]",
    );
    let sandbox = game_sandbox("no-register-form");
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("docs/lore/README.md", "# Lore\n");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `register@gdd@game-design`, `register@*@lore`, `path@*@docs/lore/` \
         and `subject@gdd@nowhere`.\n",
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for what in [
        "`register@gdd@game-design` names the game-design register, whose homes are the entries \
         of the subject register",
        "cite the entry whose home it is, as `subject@<anchor>@<entry>`",
        "`register@*@lore` names `*`, which names a component register's homes, and the lore \
         register is attached to core-mock",
        "`path@*@docs/lore/` names the homes of the lore register by their path",
        "write `register@<component>@lore` for one of core-mock",
        "define it in the home at its own directory of `gdd`",
    ] {
        assert!(stdout.contains(what), "no finding `{what}`:\n{stdout}");
    }
}

/// The game manifest with a second location, `zz` at aa-lore/, carrying the same Directory
/// register at its own path, so one register keeps two homes.
fn two_homes_manifest() -> String {
    GAME_MANIFEST.replace(
        "[registers.subject]",
        "[locations.zz]\npath = \"aa-lore\"\nregisters = [\"subject\"]\n\n[registers.subject]",
    )
}

/// The claim: the order of `design@model@a-placed-name-reads-as-nothing-else` decides every
/// clash: a spec before any declared entry, even where a refused entry of another register holds
/// the name first; among one register's entries, the first by path, whichever home holds it; and
/// an entry named `index` is refused, since it is no id of two segments and would read as its own
/// home's listing.
#[test]
fn an_entry_s_name_gives_way_to_a_spec_and_to_an_earlier_path() {
    let sandbox = game_sandbox("entry-name-order");
    let manifest = two_homes_manifest().replace(
        "[walk]",
        "[locations.world]\npath = \"world\"\nregisters = [\"area\"]\n\n\
         [registers.area]\nscope = \"opt-in\"\nshape = \"directory\"\ndir = \".\"\n\
         carries = [\"game-design\"]\n\n[walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("aa-lore/README.md", "# Lore\n");
    sandbox.write("aa-lore/close-combat/README.md", "# Combat lore\n");
    sandbox.write("world/README.md", "# World\n");
    sandbox.write("world/war-economy/README.md", "# A market\n");
    sandbox.write(
        "docs/plans/specs/war-economy/README.md",
        "# A spec named war-economy\n",
    );
    sandbox.write("game-design/index/README.md", "# An entry named index\n");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for what in [
        // aa-lore/close-combat sorts before game-design/close-combat.
        "the subject entry `close-combat` is no anchor: its name is also the name of an entry of \
         `subject`",
        // The area entry is refused for the spec, and the subject entry too, for the spec
        // rather than for the refused area entry.
        "the area entry `war-economy` is no anchor: its name is also the name of a spec",
        "the subject entry `war-economy` is no anchor: its name is also the name of a spec",
        "the subject entry `index` is no anchor: its name is not two or more lower-case words \
         joined by hyphens",
    ] {
        assert!(stdout.contains(what), "no finding `{what}`:\n{stdout}");
    }
    assert_eq!(
        stdout.matches("entry `close-combat` is no anchor").count(),
        1,
        "{stdout}"
    );
    assert!(
        stdout.contains("game-design/close-combat  the subject entry `close-combat`"),
        "the later path is the one refused:\n{stdout}"
    );
}

/// The claim: a Directory register kept by two homes lists in each home's index the entries of
/// that home alone, and an entry of a component-scoped Directory register is placed under every
/// component's `docs/<dir>/`.
#[test]
fn each_home_of_a_directory_register_lists_its_own_entries() {
    let sandbox = game_sandbox("directory-two-homes");
    sandbox.write("knowledge-architect.toml", &two_homes_manifest());
    sandbox.write("aa-lore/README.md", "# Lore\n");
    sandbox.write("aa-lore/high-magic/README.md", "# Magic\n");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let here = std::fs::read_to_string(sandbox.path("game-design/index.md")).expect("an index");
    let there = std::fs::read_to_string(sandbox.path("aa-lore/index.md")).expect("an index");
    assert!(
        here.contains("\n2 entries\n") && !here.contains("high-magic"),
        "{here}"
    );
    assert!(
        there.contains("\n1 entry\n") && there.contains("| high-magic |"),
        "{there}"
    );

    let manifest = GAME_MANIFEST.replace(
        "[walk]",
        "[registers.area]\nscope = \"component\"\nshape = \"directory\"\ndir = \"areas\"\n\
         carries = [\"game-design\"]\n\n[walk]",
    );
    sandbox.write("knowledge-architect.toml", &manifest);
    sandbox.write("docs/areas/README.md", "# Areas\n");
    sandbox.write(
        "docs/areas/far-north/README.md",
        "# North\n\n- [Paths](paths.md)\n",
    );
    sandbox.write(
        "docs/areas/far-north/paths.md",
        "# Paths\n\n### A path `##a-path`\n",
    );
    std::fs::remove_dir_all(sandbox.path("aa-lore")).expect("the second home");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l == "far-north  area  docs/areas/far-north"),
        "{out}"
    );
}

/// The claim: an entry's name is no anchor word, so a span headed by it is silent, and a path of
/// either path kind to an entry's directory or README, through the escape anchor or as a
/// `planned` path the tree now holds, is refused with the entry's reference as the repair.
#[test]
fn every_path_to_an_entry_s_directory_names_the_entry() {
    let sandbox = game_sandbox("entry-path-forms");
    sandbox.write(
        "README.md",
        "# core-mock\n\nSee `close-combat@north` and `path@elsewhere@game-design/close-combat/README.md`.\n",
    );
    sandbox.write(
        "docs/plans/specs/a-plan/README.md",
        "# A plan\n\nIt creates `planned@gdd@close-combat/`.\n",
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(!stdout.contains("close-combat@north"), "{stdout}");
    for span in [
        "`path@elsewhere@game-design/close-combat/README.md` cites an entry by its path",
        "`planned@gdd@close-combat/` cites an entry by its path",
    ] {
        assert!(stdout.contains(span), "no finding `{span}`:\n{stdout}");
    }
    assert!(
        stdout
            .matches("cite it as `subject@gdd@close-combat`")
            .count()
            >= 2,
        "{stdout}"
    );
}

/// AC4 of the spec of the graded entries' assembly: `id` answers a free id with exit 0, lists
/// every entity defining an id with exit 1, reports an argument outside the grammar with exit 1,
/// and refuses an incomplete model with exit 2. Mutation checked: the call of
/// `complete_working_tree` in `id` deleted, which answers `free` over a tree missing a home.
#[test]
fn id_answers_free_defined_and_malformed_ids_and_refuses_an_incomplete_model() {
    let (sandbox, _) = worklist_project("id-lookup");
    // The design entry `first-head` of the root, and an issue of the same id in `widget`.
    sandbox.write(
        "widget/docs/open-issues/first-head.md",
        &worklist_issue("nothing"),
    );
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["index"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    sandbox.stage();

    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(stdout, "no-such-thing  free\n");

    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing", "first-head", "two"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("no-such-thing  free"), "{stdout}");
    assert!(
        stdout.contains("design@core-mock@first-head")
            && stdout.contains("issue@widget@first-head"),
        "{stdout}"
    );
    assert!(
        stdout.contains("two            not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+"),
        "{stdout}"
    );

    // Each answer alone gives its own exit: a defined id, and a malformed one.
    let (stdout, _, code) = sandbox.run(&["id", "first-head"]);
    assert_eq!(code, 1, "{stdout}");
    let (stdout, _, code) = sandbox.run(&["id", "two"]);
    assert_eq!(code, 1, "{stdout}");

    // A phase-2 finding: a home every Component carries, deleted and staged.
    std::fs::remove_file(sandbox.path("widget/docs/tripwires.md")).expect("a home removed");
    sandbox.stage();
    let (stdout, stderr, code) = sandbox.run(&["id", "no-such-thing"]);
    assert_eq!(code, 2, "{stdout}{stderr}");
    assert!(!stdout.contains("free"), "{stdout}");
    assert!(stderr.contains("the model is incomplete"), "{stderr}");
    assert!(stderr.contains("No id is answered over it"), "{stderr}");
    assert!(!stderr.contains("Nothing was written"), "{stderr}");
}

/// `id` refuses an argument holding `@` with the repair of giving the id alone, beside the grammar,
/// a goal's reference included, and refuses a malformed id without `@` with the grammar alone; the
/// exit code stays 1. Mutation checked: in `not_an_id` of `id`, the condition
/// `candidate.contains('@')` replaced by `true`, which adds the repair to `two`; and by `false`,
/// which drops it from the references.
#[test]
fn id_names_the_repair_of_an_argument_given_as_a_reference() {
    let (sandbox, _) = worklist_project("id-reference");
    let (stdout, stderr, code) =
        sandbox.run(&["id", "design@core-mock@first-head", "goal@top-goal", "two"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let grammar = "not an id: an id matches [a-z0-9]+(-[a-z0-9]+)+";
    let repair = "; give the id alone, the part after the last `@`";
    assert_eq!(
        stdout,
        format!(
            "design@core-mock@first-head  {grammar}{repair}\n\
             goal@top-goal                {grammar}{repair}\n\
             two                          {grammar}\n"
        ),
        "{stdout}"
    );
}

/// `id` prints a harness kind's entity in the form `show` takes, with no anchor for a skill and
/// with its owner for a section. Mutation checked: in `id`, the empty-anchor branch made never to
/// match, which prints `skill@@<name>`; caught.
#[test]
fn id_prints_a_skill_and_a_section_in_their_reference_forms() {
    let sandbox = harnessed("id-harness");
    let (stdout, stderr, code) = sandbox.run(&["id", "knowledge-architect-review", "review-axes"]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(
        stdout.contains("  skill@knowledge-architect-review\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("skill@knowledge-architect-review@review-axes"),
        "{stdout}"
    );
    assert!(!stdout.contains("@@"), "{stdout}");
}

/// The claim: `klarch` lists the checker's library among those it links, so a copy of it at another
/// path than the binary's is refused, and the refusal names its package.
#[test]
fn a_copy_of_the_checker_s_library_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-check",
        "minimal",
        &[(
            "crates/check/Cargo.toml",
            "[package]\nname = \"knowledge-architect-check\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["issues"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-check` was compiled"),
        "{stderr}"
    );
}

/// The claim of a refused invocation: exit 2, and the project left as it was.
fn refused_with_an_untouched_tree(sandbox: &Sandbox, args: &[&str]) {
    let status = || {
        let out = sandbox
            .git_command(&["status", "--porcelain", "--ignored"])
            .output()
            .expect("git status");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let before = status();
    let (out, stderr, code) = sandbox.run(args);
    assert_eq!(code, 2, "{args:?}: {out}{stderr}");
    assert_eq!(status(), before, "{args:?} touched the tree");
}

/// A sandbox, a work list `worklist --out` wrote outside it, which `--verify` would otherwise
/// answer about with exit 1, and a directory outside it that holds nothing, which `--out` would
/// otherwise write. So the refusal is the only thing that can make these runs exit 2.
fn with_a_work_list(tag: &str) -> (Sandbox, String, PathBuf) {
    let sandbox = Sandbox::new(tag, "dirhome");
    let written = sandbox.outside("written");
    let (out, stderr, code) = sandbox.run(&["worklist", "--out", written.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}{stderr}");
    let fresh = sandbox.outside("fresh");
    (sandbox, written.to_str().unwrap().to_string(), fresh)
}

#[test]
fn check_fix_with_staged_is_refused_in_a_tree_it_leaves_as_it_was() {
    let sandbox = Sandbox::new("refused-fix-staged", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["check", "--fix", "--staged"]);
}

#[test]
fn worklist_out_with_verify_is_refused() {
    let (sandbox, written, fresh) = with_a_work_list("refused-out-verify");
    let args = [
        "worklist",
        "--out",
        fresh.to_str().unwrap(),
        "--verify",
        &written,
    ];
    refused_with_an_untouched_tree(&sandbox, &args);
    assert!(!fresh.exists(), "the refused run wrote the work list");
}

#[test]
fn worklist_with_neither_out_nor_verify_is_refused() {
    let sandbox = Sandbox::new("refused-worklist-neither", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["worklist"]);
}

#[test]
fn worklist_verify_with_a_bound_is_refused() {
    let (sandbox, written, _) = with_a_work_list("refused-verify-bound");
    refused_with_an_untouched_tree(
        &sandbox,
        &["worklist", "--verify", &written, "--bound", "5"],
    );
}

#[test]
fn worklist_verify_with_a_seed_is_refused() {
    let (sandbox, written, _) = with_a_work_list("refused-verify-seed");
    let args = ["worklist", "--verify", &written, "--seed", "design@a-b@c-d"];
    refused_with_an_untouched_tree(&sandbox, &args);
}

/// A command line of the shipped declaration, so the walk below names no command.
#[derive(clap::Parser)]
struct Declared {
    #[command(subcommand)]
    command: knowledge_architect::cli::Command,
}

/// Every leaf command of `command`, as the arguments that reach it.
fn leaves(command: &clap::Command, path: Vec<String>, out: &mut Vec<Vec<String>>) {
    let subcommands: Vec<&clap::Command> = command
        .get_subcommands()
        .filter(|c| c.get_name() != "help")
        .collect();
    if subcommands.is_empty() {
        out.push(path);
        return;
    }
    for sub in subcommands {
        let mut next = path.clone();
        next.push(sub.get_name().to_string());
        leaves(sub, next, out);
    }
}

/// The claim of `design@cli@a-refusal-by-arguments-writes-nothing`, over every command the declaration
/// holds, a future one included: an argument the command does not declare is exit 2, and the
/// project is left as it was.
#[test]
fn every_command_refuses_an_argument_it_does_not_declare() {
    use clap::CommandFactory;
    let mut commands = Vec::new();
    leaves(&Declared::command(), Vec::new(), &mut commands);
    assert!(commands.len() > 1, "the walk found {commands:?}");
    let sandbox = Sandbox::new("refused-unknown", "minimal");
    for command in commands {
        let mut args: Vec<&str> = command.iter().map(String::as_str).collect();
        args.push("--no-such-argument");
        refused_with_an_untouched_tree(&sandbox, &args);
    }
}

#[test]
fn a_command_missing_a_required_argument_is_refused() {
    let sandbox = Sandbox::new("refused-missing", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["show"]);
}

/// The directory holds nothing and lies outside the project, so `--out` would write it were the
/// bound accepted.
#[test]
fn a_value_the_argument_cannot_read_is_refused() {
    let (sandbox, _, fresh) = with_a_work_list("refused-unreadable");
    let args = [
        "worklist",
        "--out",
        fresh.to_str().unwrap(),
        "--bound",
        "many",
    ];
    refused_with_an_untouched_tree(&sandbox, &args);
    assert!(!fresh.exists(), "the refused run wrote the work list");
}

/// The claim: `tripwires` takes the text it filters on.
#[test]
fn tripwires_filter_on_their_terms() {
    let sandbox = Sandbox::new("tripwires-terms", "dirhome");
    let (out, stderr, code) = sandbox.run(&["tripwires", "no-row-holds-this-text"]);
    assert_eq!(code, 1, "{out}{stderr}");
}

/// The claim: `klarch` lists the crate of installed text among those it links.
#[test]
fn a_copy_of_the_installed_text_s_crate_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-skills",
        "minimal",
        &[(
            "crates/agent-skills/Cargo.toml",
            "[package]\nname = \"knowledge-architect-agent-skills\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["issues"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-agent-skills` was compiled"),
        "{stderr}"
    );
}

/// The claim: a path reference whose path holds a shape the resolver refuses, a leading slash or
/// an upward segment, at a named anchor or at `*`, is one finding at its line, and the rest of the
/// run goes on: git is asked nothing about such a path, since `git check-ignore` fails the whole
/// batch over a path outside the repository. Mutation checked: removing the test of `refused` from
/// the span arm of `ignore_queries` makes the run exit 2 with git's `outside repository`.
#[test]
fn a_refused_path_shape_is_one_finding_and_the_run_goes_on() {
    let sandbox = Sandbox::seeded(
        "refused-span",
        "core",
        &[(
            "README.md",
            "# core-mock\n\nA mock project for the binary.\n\n\
             See `path@core-mock@/etc/passwd`, `path@core-mock@../outside.md` and `path@*@/x.md`.\n",
        )],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(!err.contains("check-ignore"), "{err}");
    assert_eq!(
        out.matches("a leading slash is outside the project's namespace")
            .count(),
        2,
        "{out}"
    );
    assert_eq!(
        out.matches("an upward segment is anchored at the wrong place by definition")
            .count(),
        1,
        "{out}"
    );
}

// --- the register `goal` is the root's alone, and is cited with no anchor ----------------------

/// The claim: a goals home in a Component other than the root is refused, at phase 2, with the
/// repair of its case: deleted where it holds no goal, its goals moved where it holds one; and the
/// same Component with no goals home passes. Mutations checked, in `foreign_root_homes` of
/// `path@model@src/tree.rs`: the presence test made `if true {`, which reports nothing; and
/// `holds_entries` made `false`, which names the deletion for a home holding a goal; each caught.
#[test]
fn a_goals_home_in_a_component_is_refused_with_the_repair_of_its_case() {
    let (out, err, code) = core_with_a_part("goals-home-none", &[]).run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let empty = core_with_a_part(
        "goals-home-empty",
        &[("part/docs/goals.md", "# Goals — part\n\nNo entry.\n")],
    );
    let (out, err, code) = empty.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("`part/docs/goals.md` is a home of the goal register in the component `part`"),
        "{out}"
    );
    assert!(out.contains("delete it; it holds no entry"), "{out}");
    assert!(out.contains("phase"), "{out}");

    let holding = core_with_a_part(
        "goals-home-holding",
        &[(
            "part/docs/goals.md",
            "# Goals — part\n\n## A goal of the part `##part-goal`\n\nIt.\n",
        )],
    );
    let (out, err, code) = holding.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("move each entry to the root's home"), "{out}");
    assert!(!out.contains("delete it; it holds no entry"), "{out}");

    // A heading with no slug defines no goal, so its home is deleted like an empty one.
    let unslugged = core_with_a_part(
        "goals-home-unslugged",
        &[(
            "part/docs/goals.md",
            "# Goals — part\n\n## Notes\n\nProse.\n",
        )],
    );
    let (out, err, code) = unslugged.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("delete it; it holds no entry"), "{out}");
}

/// The claim: a goals home in a Component in its directory shape is refused too, its repair by
/// what its files hold. Mutations checked, in `foreign_root_homes` of `path@model@src/tree.rs`:
/// `for home in [file, base] {` made `for home in [file] {`, which leaves the directory unreported;
/// and the file filter `d.rel == home || d.rel.starts_with(&home)` made `d.rel == home`, which tells
/// a directory holding a goal to be deleted; each caught.
#[test]
fn a_goals_home_in_a_component_in_its_directory_shape_is_refused() {
    let empty = core_with_a_part(
        "goals-dir-empty",
        &[("part/docs/goals/README.md", "# Goals — part\n\nNo entry.\n")],
    );
    let (out, err, code) = empty.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("`part/docs/goals` is a home of the goal register in the component `part`"),
        "{out}"
    );
    assert!(out.contains("delete it; it holds no entry"), "{out}");

    let holding = core_with_a_part(
        "goals-dir-holding",
        &[
            (
                "part/docs/goals/README.md",
                "# Goals — part\n\n- [One](one.md)\n",
            ),
            (
                "part/docs/goals/one.md",
                "# One\n\n## A goal of the part `##part-goal`\n\nIt.\n",
            ),
        ],
    );
    let (out, err, code) = holding.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("move each entry to the root's home"), "{out}");
}

/// The claim: a goal is cited `goal@<id>` whichever theme file of the root's goals home in its
/// directory shape holds it. Test: the `dirhome` mock, whose goals home is a directory, with a
/// second theme file and a design head citing a goal of each.
#[test]
fn a_goal_is_cited_with_no_anchor_whatever_theme_file_holds_it() {
    let sandbox = Sandbox::seeded(
        "goal-theme-files",
        "dirhome",
        &[(
            "docs/goals/two-goal.md",
            "# Two\n\n## A second goal `##second-goal`\n\nIt.\n",
        )],
    );
    let readme = std::fs::read_to_string(sandbox.path("docs/goals/README.md")).expect("a README");
    sandbox.write(
        "docs/goals/README.md",
        &format!("{readme}- [Two](two-goal.md)\n"),
    );
    let first = std::fs::read_to_string(sandbox.path("docs/goals/one-goal.md")).expect("one goal");
    let slug = first
        .lines()
        .find_map(|l| {
            l.split("`##")
                .nth(1)
                .map(|s| s.trim_end_matches('`').to_string())
        })
        .expect("a slug");
    let design =
        std::fs::read_to_string(sandbox.path("docs/design/README.md")).expect("a design home");
    sandbox.write(
        "docs/design/README.md",
        &format!("{design}\nIt serves `goal@{slug}` and `goal@second-goal`.\n"),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The claim: a location that declares the register `goal` is refused, the register dropped from
/// its row and the run stopped at phase 1, the manifest's phase. Mutation checked: the refusal in `resolve_anchors` of
/// `path@model@src/manifest.rs`, `if known.scope == Scope::Root {` made `if false {`; caught.
#[test]
fn a_location_that_declares_the_goal_register_is_refused() {
    let manifest = std::fs::read_to_string(source("core").join("knowledge-architect.toml"))
        .expect("the core manifest");
    let manifest =
        format!("{manifest}\n[locations.notes]\npath = \"notes\"\nregisters = [\"goal\"]\n");
    let sandbox = Sandbox::seeded(
        "goal-location",
        "core",
        &[
            ("knowledge-architect.toml", &manifest),
            ("notes/goals.md", "# Goals — notes\n\nNo entry.\n"),
        ],
    );
    let (out, err, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("[locations.notes] carries `goal`, which the project's root alone carries"),
        "{out}"
    );
    assert!(!out.contains("notes/goals.md:"), "{out}");
}

/// The claim: a goal is cited `goal@<id>` and the root's goals home `register@goal`, and each
/// anchored form is refused with the form with no anchor as its repair. Mutations checked, in
/// `candidate` of `path@model@src/entity.rs`: the arm of a root-scoped register made to fall
/// through, `if anchors.registers.is_root_register(kind.name()) {` made `if false {`, which
/// refuses `goal@<id>` as two segments; the `register` arm's no-anchor case made to fall
/// through, `None if anchors.registers.is_root_register(rest)` made `None if false`, which refuses
/// `register@goal`; and its anchored case, `Some((_, id)) if anchors.registers.is_root_register(id)`
/// made `Some((_, id)) if false`, which accepts `register@core-mock@goal`; each caught.
#[test]
fn a_goal_is_cited_with_no_anchor_and_each_anchored_form_is_refused() {
    let goals = "# Goals — core-mock\n\n## A goal of the root `##core-goal`\n\nIt.\n";
    let cited = core_with_a_part(
        "goal-forms-ok",
        &[
            ("docs/goals.md", goals),
            (
                "part/docs/design.md",
                "# part — design\n\nIt serves `goal@core-goal`, in `register@goal`.\n",
            ),
        ],
    );
    let (out, err, code) = cited.run(&["check"]);
    assert_eq!(code, 0, "{out}{err}");

    let anchored = core_with_a_part(
        "goal-forms-anchored",
        &[
            ("docs/goals.md", goals),
            (
                "part/docs/design.md",
                "# part — design\n\nIt serves `goal@core-mock@core-goal`, in \
                 `register@core-mock@goal`, or `register@*@goal`.\n",
            ),
        ],
    );
    let (out, err, code) = anchored.run(&["check"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("`goal@core-mock@core-goal` is malformed")
            && out.contains("write `<kind>@<id>` with no anchor"),
        "{out}"
    );
    for span in ["`register@core-mock@goal`", "`register@*@goal`"] {
        assert!(
            out.contains(&format!("{span} is malformed")),
            "{span}: {out}"
        );
    }
    assert!(
        out.contains("write `register@<register>` with no anchor"),
        "{out}"
    );
}

/// The claim: `show` resolves a goal and the root's goals home in the forms with no anchor, as the
/// check does, and lists each citation; `id` prints a goal in that form; an anchored form is
/// refused by `show` as malformed. Mutation checked: `spelled` of `path@model@src/entity.rs`
/// spelling every reference with its anchor, `if anchor.is_empty() || root_register(kind) ||`
/// made `if anchor.is_empty() ||`, which makes `id` print `goal@core-mock@core-goal`; caught.
#[test]
fn show_and_id_answer_a_goal_in_the_form_with_no_anchor() {
    let sandbox = core_with_a_part(
        "goal-forms-show",
        &[
            (
                "docs/goals.md",
                "# Goals — core-mock\n\n## A goal of the root `##core-goal`\n\nIt.\n",
            ),
            (
                "part/docs/design.md",
                "# part — design\n\nIt serves `goal@core-goal`, in `register@goal`.\n",
            ),
        ],
    );
    let (out, err, code) = sandbox.run(&["show", "goal@core-goal"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("part/docs/design.md:3"), "{out}");
    let (out, err, code) = sandbox.run(&["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("docs/goals.md"), "{out}");
    for refused in [
        "goal@core-mock@core-goal",
        "register@core-mock@goal",
        "register@*@goal",
    ] {
        let (out, err, code) = sandbox.run(&["show", refused]);
        assert_eq!(code, 2, "{refused}: {out}{err}");
        assert!(err.contains("is malformed"), "{refused}: {err}");
    }
    let (out, err, code) = sandbox.run(&["id", "core-goal"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.contains("goal@core-goal"), "{out}");
    assert!(!out.contains("goal@core-mock@"), "{out}");
}

/// The variable that tells this test executable it was started by [`show_in_a_child`]: the
/// project's directory, the checker directory or nothing, and the reference, separated by the unit
/// separator.
const SHOW_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_SHOW_CHILD";

/// Not a test of its own: does nothing unless started by [`show_in_a_child`]. Then it runs `show`
/// through `cli::run` with the checker directory it is given, and exits 0 where `show` returned
/// `ExitCode::SUCCESS` and 1 for any other code; an `Err` from `cli::run` panics, which fails the
/// child.
#[test]
fn show_child_entry() {
    let Ok(joined) = std::env::var(SHOW_CHILD) else {
        return;
    };
    let parts: Vec<&str> = joined.split('\u{1f}').collect();
    let [root, checker, reference] = parts[..] else {
        panic!("three parts in {joined:?}");
    };
    let manifest = knowledge_architect::Manifest::find(Path::new(root)).expect("the manifest");
    let dirs: Vec<&Path> = if checker.is_empty() {
        Vec::new()
    } else {
        vec![Path::new(checker)]
    };
    let command = knowledge_architect::cli::Command::Show(knowledge_architect::cli::ShowArgs {
        reference: reference.to_string(),
    });
    let code =
        knowledge_architect::cli::run(command, &manifest, &dirs, &mut []).expect("show runs");
    std::process::exit(if code == std::process::ExitCode::SUCCESS {
        0
    } else {
        1
    });
}

/// The stdout of `show` run through `cli::run` over `root`, with `checker` as its checker
/// directory, in a child process of this test executable: `show` writes to the process's stdout,
/// which a test in process cannot read. This harness, [`SHOW_CHILD`] and [`show_child_entry`] exist
/// because a typed command prints rather than returning its data,
/// `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
fn show_in_a_child(root: &Path, checker: Option<&Path>, reference: &str) -> String {
    let checker = checker.map(|c| c.display().to_string()).unwrap_or_default();
    let out = Command::new(std::env::current_exe().expect("the test executable"))
        .args([
            "--exact",
            "show_child_entry",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(
            SHOW_CHILD,
            format!("{}\u{1f}{checker}\u{1f}{reference}", root.display()),
        )
        .output()
        .expect("the child runs");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    stdout
}

/// A Rust source whose unbound string literal cites `reference`, which the walk reads as a
/// citation unless a checker directory covers it.
fn a_tool_citing(reference: &str) -> String {
    format!("pub fn f() {{\n    println!(\"{{}}\", \"`{reference}`\");\n}}\n")
}

/// The claim: `cli::run` hands `show` the checker directories it is given, so a reference in an
/// unbound string literal under one of them is not listed among the entry's citations, per
/// `design@check@checker-source-literals-are-data`; with none, it is. The binary's own
/// directories lie outside every sandbox, so this calls `cli::run`, in a child process whose
/// stdout it reads. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `query::show(manifest, &args.reference, checker)` made
/// `query::show(manifest, &args.reference, &[])`; caught.
#[test]
fn run_hands_show_the_checker_directories() {
    let sandbox = Sandbox::new("run-checker-show", "minimal");
    sandbox.write(
        "tool/src/lib.rs",
        &a_tool_citing("design@minimal@mock-anchor"),
    );
    sandbox.stage();
    let tool = sandbox.path("tool");
    let covered = show_in_a_child(&sandbox.dir, Some(&tool), "design@minimal@mock-anchor");
    assert!(covered.contains("referenced at:"), "{covered}");
    assert!(!covered.contains("tool/src/lib.rs"), "{covered}");
    let live = show_in_a_child(&sandbox.dir, None, "design@minimal@mock-anchor");
    assert!(live.contains("tool/src/lib.rs:2"), "{live}");
}

/// The claim: `cli::run` hands `worklist --out` the checker directories it is given, so the
/// snapshot's inbound list of an entry holds no site in an unbound string literal under one of
/// them; with none, it does. Mutation checked: in `run` of `path@cli@src/cli/mod.rs`,
/// `query::worklist(manifest, &worklist_mode(&args)?, checker)` made
/// `query::worklist(manifest, &worklist_mode(&args)?, &[])`; caught.
#[test]
fn run_hands_worklist_the_checker_directories() {
    let (sandbox, out) = worklist_project("run-checker-worklist");
    sandbox.write(
        "tool/src/lib.rs",
        &a_tool_citing("design@core-mock@first-head"),
    );
    sandbox.stage();
    let manifest = knowledge_architect::Manifest::find(&sandbox.dir).expect("the manifest");
    let tool = sandbox.path("tool");
    let shown = |dir: &Path, checker: &[&Path]| {
        let command = knowledge_architect::cli::Command::Worklist(Box::new(
            knowledge_architect::cli::WorklistArgs {
                out: Some(dir.to_path_buf()),
                verify: None,
                check: None,
                titles: None,
                left_out: None,
                bound: 40000,
                seeds: Vec::new(),
                pull_ins: Vec::new(),
                planned: Vec::new(),
                components: Vec::new(),
                work: Vec::new(),
                subjects: Vec::new(),
                since: None,
                seeds_from: None,
            },
        ));
        let code = knowledge_architect::cli::run(command, &manifest, checker, &mut [])
            .expect("the work list is written");
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        std::fs::read_to_string(dir.join("shown.md")).expect("shown.md")
    };
    let covered = shown(&out, &[&tool]);
    assert!(
        covered.contains("=== design@core-mock@first-head"),
        "{covered}"
    );
    assert!(!covered.contains("tool/src/lib.rs"), "{covered}");
    let live_dir = out.with_extension("live");
    let live = shown(&live_dir, &[]);
    assert!(live.contains("tool/src/lib.rs:2"), "{live}");
}

/// The claim: a working directory that no longer exists is exit 2, naming the working directory
/// as what could not be read. Mutation checked: in `locate` of `path@cli@src/cli/mod.rs`,
/// `format!("cannot read the working directory: {e}")` made `{ let _ = e; String::new() }`,
/// which prints `error: ` alone; caught. For Linux alone, where a program can start in a working directory
/// that is removed and asking for its path fails, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_working_directory_that_is_gone_is_exit_two_naming_it() {
    let scratch = tempfile::TempDir::with_prefix("klarch-gone-cwd-").expect("a scratch directory");
    let dir = scratch.path().join("gone");
    std::fs::create_dir(&dir).expect("the directory");
    // The shell enters the directory and removes it, so the binary starts in a working directory
    // that is gone, which `current_dir` cannot read.
    let out = Command::new("sh")
        .arg("-c")
        .arg("cd \"$1\" && rmdir \"$1\" && exec \"$2\" anchors")
        .arg("sh")
        .arg(&dir)
        .arg(klarch())
        .output()
        .expect("the shell runs");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(!dir.exists(), "the shell removed the directory");
    assert!(
        stderr.contains("error: cannot read the working directory: "),
        "{stderr}"
    );
}

/// The claim: `install-agent-skills` over a manifest holding a declaration the tool refused
/// installs nothing and exits 2, naming the command that reports it. Mutation checked: in
/// `install_agent_skills` of `path@check@src/commands/mod.rs`,
/// `if !manifest.complaints().is_empty() {` made `if false {`, which installs the shipped set;
/// caught.
#[test]
fn install_agent_skills_refuses_a_manifest_holding_a_refused_declaration() {
    let sandbox = Sandbox::new("install-refused", "core");
    sandbox.serve_claude();
    let path = sandbox.path("knowledge-architect.toml");
    let manifest = std::fs::read_to_string(&path).expect("the manifest");
    std::fs::write(&path, format!("{manifest}\n[rules]\nkept = true\n")).expect("a table added");
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["install-agent-skills"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("the manifest holds declarations this tool refused"),
        "{err}"
    );
    assert!(err.contains("Nothing was installed"), "{err}");
    assert!(
        !sandbox.path(".claude").exists(),
        "nothing is installed: {out}"
    );
}

/// The claim: a file at the path of a home's other shape is no home: a file beside a file
/// register's directory, or beside a plan register's, named as a heading home's file would be,
/// and a file at a heading register's directory path. Mutations checked, in `anchors` of
/// `path@query@src/anchors.rs`: `if register.shape == Shape::Heading && listed(&home.file) {` made
/// `if listed(&home.file) {`, which prints `docs/open-issues.md` as the issue register's home;
/// the same line made `if register.shape != Shape::File && listed(&home.file) {`, which prints
/// `docs/plans/milestones.md` as the milestone register's; and `l.starts_with(p) && l != p` made
/// `l.starts_with(p)`, which prints `docs/tripwires/` as the tripwire register's; each caught.
#[test]
fn anchors_takes_no_file_at_a_home_s_other_path_for_the_home() {
    let sandbox = Sandbox::new("anchors-other-shape", "dirhome");
    sandbox.write("docs/open-issues.md", "# Not the issue home\n");
    sandbox.write("docs/plans/milestones.md", "# Not the milestone home\n");
    sandbox.write("docs/tripwires", "not the tripwire home\n");
    sandbox.stage();
    let (out, stderr, code) = sandbox.run(&["anchors"]);
    assert_eq!(code, 0, "{out}{stderr}");
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["issue", "docs/open-issues/"])),
        "{out}"
    );
    assert!(
        out.lines().any(|l| l
            .split_whitespace()
            .eq(["milestone", "docs/plans/milestones/"])),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.split_whitespace().eq(["tripwire", "docs/tripwires.md"])),
        "{out}"
    );
}

/// The claim: `tripwires` lists its rows by anchor then id; a first term naming an anchor keeps
/// that anchor's rows, and the terms after it keep the rows whose id or title holds them; and
/// `--guarding` takes a reference in backticks. Mutations checked, in `tripwires` of
/// `path@query@src/rows.rs`: `anchor.is_none_or(|a| r.anchor == a)` made `true`, which keeps the
/// root's row under `part`; the test of `needle` removed, which keeps both of `part`'s rows; and
/// `.map(|g| g.trim_matches('`').to_string())` made `.map(|g| g.to_string())`, which keeps no row;
/// each caught. The sort by anchor then id is a regression guard: the entity table is a map
/// ordered by kind, anchor and id, so removing the sort changes no order today, and survives.
#[test]
fn tripwires_filters_by_anchor_and_text_and_takes_a_reference_in_backticks() {
    let sandbox = core_with_a_part(
        "tripwires-filters",
        &[
            (
                "docs/tripwires.md",
                "# Tripwires — core-mock\n\n\
                 ## Guarding `design@core-mock@one-decision`: the root's premise `##root-premise`\n\n\
                 **Fires when:** x.\n",
            ),
            (
                "part/docs/tripwires.md",
                "# part — tripwires\n\n\
                 ## Guarding `design@core-mock@one-decision`: a later premise `##zeta-premise`\n\n\
                 **Fires when:** x.\n\n\
                 ## Guarding `design@core-mock@one-decision`: an earlier premise `##alpha-premise`\n\n\
                 **Fires when:** x.\n",
            ),
        ],
    );
    let ids = |out: &str| -> Vec<String> {
        out.lines()
            .skip(1)
            .map(|l| l.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
            .collect()
    };
    let (all, err, code) = sandbox.run(&["tripwires"]);
    assert_eq!(code, 0, "{all}{err}");
    assert_eq!(
        ids(&all),
        [
            "core-mock root-premise",
            "part alpha-premise",
            "part zeta-premise"
        ],
        "{all}"
    );
    let (part, _, code) = sandbox.run(&["tripwires", "part"]);
    assert_eq!(code, 0, "{part}");
    assert_eq!(
        ids(&part),
        ["part alpha-premise", "part zeta-premise"],
        "{part}"
    );
    let (later, _, code) = sandbox.run(&["tripwires", "part", "later"]);
    assert_eq!(code, 0, "{later}");
    assert_eq!(ids(&later), ["part zeta-premise"], "{later}");
    let (guarding, _, code) =
        sandbox.run(&["tripwires", "--guarding", "`design@core-mock@one-decision`"]);
    assert_eq!(code, 0, "{guarding}");
    assert_eq!(ids(&guarding).len(), 3, "{guarding}");
}

/// The claim: `show` takes a reference in backticks, as one is written in a document; a path
/// reference naming no anchor is a negative answer, exit 1, naming the anchors; and the citations
/// of a Component's home of a register, named and through `*`, are listed in the order of their
/// sites, by file then by line. Mutations checked, in `path@query@src/show.rs`: in `show`,
/// `let reference = reference.trim_matches('`');` made `let reference: &str = reference;`, which
/// refuses the reference as not one; the `no anchor is named` arm's `ExitCode::FAILURE` made
/// `ExitCode::SUCCESS`; in `cited_at`, the `sort_by` of the sites removed, which lists the named
/// citation before the one through `*` above it; and
/// `sites.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));` made
/// `sites.sort_by(|a, b| a.line.cmp(&b.line));`, which lists `docs/rejected.md:3` before
/// `README.md:6`; each caught.
#[test]
fn show_takes_backticks_answers_no_anchor_with_one_and_orders_its_citations() {
    let sandbox = Sandbox::new("show-forms", "dirhome");
    sandbox.write(
        "docs/rejected.md",
        "# Rejected alternatives\n\nEvery component's tripwires sit in `register@*@tripwire`.\n\n\
         This one's sit in `register@dirhome@tripwire`.\n",
    );
    // A later line in a file whose path sorts first: the order is by file before line.
    let readme = std::fs::read_to_string(sandbox.path("README.md")).expect("the README");
    assert_eq!(readme.lines().count(), 4, "{readme}");
    sandbox.write(
        "README.md",
        &format!("{readme}\nIts tripwires sit in `register@dirhome@tripwire`.\n"),
    );
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["show", "`register@dirhome@tripwire`"]);
    assert_eq!(code, 0, "{out}{err}");
    let first = out.find("README.md:6").expect("the README's citation");
    let star = out
        .find("docs/rejected.md:3")
        .expect("the citation through `*`");
    let named = out.find("docs/rejected.md:5").expect("the named citation");
    assert!(first < star && star < named, "{out}");

    let (out, err, code) = sandbox.run(&["show", "path@no-such-anchor@README.md"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("no anchor is named no-such-anchor; the anchors are"),
        "{out}"
    );
}
