//! `klarch`, run as a caller runs it, with no extension registered. The tests here look at exit
//! codes, printed text, arguments and the environment. What a check finds or a command writes is
//! compared as values in `path@testing@tests/check_outcome.rs` and its modules, per
//! `design@testing@binary-tests-in-testing`, and what a lookup answers in
//! `path@testing@tests/lookups.rs`.
//!
//! Some tests have a namesake there. The name covers both, so here it can promise more than the
//! test checks, for example that nothing was written.
//!
//! A test over a mock runs in a copy, which pins this binary's version. The binary refuses the
//! `"fixture"` of the mock itself, per `design@check@checked-sentinel-values`.

mod links;
mod support;

use links::{link_dir, link_file};
use std::path::Path;
use std::process::{Command, ExitCode};
use support::fixtures::*;
use support::{
    a_tool_citing, klarch, project, refusal_in, refused_with_an_untouched_tree, run_in,
    run_with_env, Sandbox,
};

/// Stdout, stderr and the exit code of one run in a fresh copy of the mock `name`.
fn run(name: &str, args: &[&str]) -> (String, String, i32) {
    let project = project(name);
    project.run(args)
}

/// One run in `dir` with `PATH` replaced, as on a machine without `git`.
fn run_with_path(dir: &Path, args: &[&str], path: &Path) -> (String, String, i32) {
    run_with_env(dir, args, &[("PATH", path)])
}

fn check(dir: &Path) -> (i32, String) {
    let (stdout, _, code) = run_in(dir, &["check"]);
    (code, stdout)
}

#[test]
fn the_binary_passes_over_a_project_that_declares_only_what_it_reads() {
    // The smallest conformant mock, which declares no table but the built-in ones.
    let mock = project("core");
    let (code, out) = check(&mock.dir);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("checked: agents, generated, registers, lists, references\n"),
        "{out}"
    );
    assert!(out.ends_with("PASSED: no findings\n"), "{out}");
}

/// The checker reads the strings of its own source as data. The line `checker source:` shows a
/// contributor which directories that covers, per
/// `design@check@checker-directories-are-compiled-in`.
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
    // The crates that `klarch::run` lists in `linked`, in its order. When you add one, add it here, to the
    // `cargo clean` line below and to a test of a tree that holds a linked crate.
    let dirs = [
        "crates/cli",
        "crates/knowledge/check",
        "crates/version-control/git",
        "crates/cargo-reader",
        "crates/knowledge/model",
        "crates/knowledge/query",
        "crates/transcript",
        "crates/version-control/worktree-pool",
        "crates/version-control/history",
        "crates/mutate",
        "crates/knowledge/methodology",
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

/// A table that no extension reads fails the run in phase 1, with exit 1 and not 2.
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
}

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

#[test]
fn check_takes_no_selection() {
    // Every check runs on every run, in phases. A selection would cut across them.
    let (stdout, stderr, code) = run("planted", &["check", "--only", "references"]);
    assert!(stderr.contains("--only"), "{stderr}");
    assert!(stdout.is_empty(), "nothing was checked: {stdout}");
    assert_eq!(code, 2, "{stderr}");
}

#[test]
fn no_subcommand_is_not_success() {
    // Exit 0 from a run that did nothing would look like a passed check.
    let (_, stderr, code) = run("planted", &[]);
    assert_eq!(code, 2, "{stderr}");
}

/// A verdict counted apart from the printed findings could disagree with them and with the exit
/// code.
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

    // Each finding prints its repair after a `→` on a line of its own, so these lines count the
    // findings.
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

/// A binary built from another checkout would judge this tree with that checkout's rules, and write
/// that checkout's texts into it. Someone who only reads can use the binary at hand. See
/// `design@check@a-foreign-build-is-refused`.
///
/// The sandbox stands for the second checkout. It holds a crate with the binary's package name at
/// the place that `cli` has in this repository.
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
    let move_commits = [
        "history",
        "move-commits",
        "--onto",
        "HEAD",
        "--base",
        "HEAD",
    ];
    // These commands judge by the rules of the build or write its texts. Those below read, or work
    // on what belongs to no checkout. Nothing asks for a new command here, so add it to one of the
    // two lists.
    for command in [
        &["check"][..],
        &["check", "--fix"],
        &["check", "--staged"],
        &["commits"],
        &["model"],
        &["generate"],
        &["setup", "--apply"],
        &["migration", "registers"],
        &["new-component", "part", "--description", "A part"],
        &move_commits,
        &["history", "squash-scattered", "--fixups", "--base", "HEAD"],
    ] {
        let (out, stderr, code) = sandbox.run(command);
        assert_eq!(code, 2, "{command:?}: {out}{stderr}");
        assert!(stderr.contains("built from another checkout"), "{stderr}");
        assert!(
            // The binary has the profile of this test.
            stderr.contains(&format!(
                "cargo clean{} -p knowledge-architect -p knowledge-architect-check -p knowledge-architect-git -p knowledge-architect-cargo-reader -p knowledge-architect-model -p knowledge-architect-query -p knowledge-architect-transcript -p knowledge-architect-worktree-pool -p knowledge-architect-history -p knowledge-architect-mutate -p knowledge-architect-methodology`",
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
    // Our own repository pins `"self"`, which no build of another checkout satisfies.
    for pin in [knowledge_architect::CHECKER_VERSION, "self"] {
        pin_copy_to(&sandbox, pin);
        for command in [
            &["list", "issue"][..],
            &["show", "register@goal"],
            &["id", "a-free-id"],
            &["list"],
            &["partition", "design"],
            &["worktree", "list"],
            &["history", "backups"],
        ] {
            let (out, stderr, code) = sandbox.run(command);
            assert!(
                code != 2 && stderr.is_empty(),
                "{pin} {command:?}: {code} {out}{stderr}"
            );
        }
    }
}

/// Any crate that the binary links gives another checkout away, here the git crate.
#[test]
fn a_tree_holding_the_git_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-git",
        "minimal",
        &[(
            "crates/version-control/git/Cargo.toml",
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

/// The same for crates that hold the logic of a command.
#[test]
fn a_tree_holding_a_command_s_crate_at_another_path_than_the_binarys_is_refused() {
    for (directory, name) in [
        ("knowledge/query", "query"),
        ("transcript", "transcript"),
        ("version-control/history", "history"),
    ] {
        let package = format!("knowledge-architect-{name}");
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("crates/{directory}/Cargo.toml");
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

/// The same for the other linked libraries. A row of `linked` in `klarch::run` pairs a crate
/// directory with a package by hand, and these tests notice a wrong pair.
#[test]
fn a_tree_holding_a_linked_library_at_another_path_than_the_binarys_is_refused() {
    for (directory, name) in [
        ("cargo-reader", "cargo-reader"),
        ("version-control/worktree-pool", "worktree-pool"),
        ("version-control/history", "history"),
        ("mutate", "mutate"),
        ("knowledge/methodology", "methodology"),
    ] {
        let package = format!("knowledge-architect-{name}");
        let manifest = format!("[package]\nname = \"{package}\"\n");
        let path = format!("crates/{directory}/Cargo.toml");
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

/// The same for the model crate.
#[test]
fn a_tree_holding_the_model_crate_at_another_path_than_the_binarys_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-model",
        "minimal",
        &[(
            "crates/knowledge/model/Cargo.toml",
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

/// Without `git` on the path the run stops and says so. With an empty list of files, the project
/// would pass as one with nothing wrong.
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

/// Outside a Git worktree the run stops with Git's own reason.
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

/// A contributor's own ignore file is no part of the project. If it counted, an untracked document
/// would be checked on one machine and not on another. The run gets a home directory whose Git
/// configuration ignores one of the documents.
#[test]
fn a_per_user_ignore_file_does_not_decide_the_walk() {
    // The document is left untracked on purpose. Ignore rules do not touch a staged file, so with
    // one this test would pass whatever the checker does.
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

    // The same count without that home directory.
    let (plain, _, _) = sandbox.run(&["check"]);
    assert_eq!(walked_count(&out), walked_count(&plain));
}

/// The tests of `commits` below read the findings they planted out of a run. This project must
/// therefore have none of its own.
#[test]
fn the_fixture_project_is_one_the_checks_find_nothing_wrong_with() {
    let history = History::new("commit-clean");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["check"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("PASSED: no findings"), "{stdout}");
}

/// `--help` opens with the description of the binary. The library's doc comment on the command enum
/// is written for authors of other binaries.
#[test]
fn help_opens_with_the_binarys_description() {
    let description = |flag: &str| {
        let out = Command::new(klarch())
            .arg(flag)
            .output()
            .expect("the binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{stdout}");
        let (intro, _) = stdout
            .split_once("Usage:")
            .expect("usage after the introduction");
        assert!(
            !intro.trim().is_empty() && !intro.contains("flattens this enum"),
            "{stdout}"
        );
        intro.trim().to_owned()
    };
    assert_eq!(description("-h"), description("--help"));
}

/// A commit whose message alone has findings counts as failed, beside one that passes and in a
/// range of its own.
#[test]
fn a_commit_failing_on_its_message_alone_is_counted_failed() {
    let history = History::new("commit-message-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    let clean = history.commit("A subject line\n\nIt argues from `design@tiny@tiny-anchor`.\n");
    history.commit("A subject line\n\nIt names `design@tiny@nothing` and `design@tiny@none`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let (stdout, stderr, _) = history.run(&["commits", &format!("{clean}..HEAD")]);
    assert!(
        stdout.contains("1 commit, 0 passed, 1 failed"),
        "{stdout}{stderr}"
    );
}

/// Git refuses to answer about a path beyond a symbolic link. The one commit fails with exit 1, and
/// the run does not stop with 2.
#[test]
fn a_message_span_git_refuses_to_ask_about_fails_its_commit_alone() {
    let history = History::new("commit-message-beyond-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt is not `path@tiny@link/goals.md`.\n");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
}

/// Git's refusal to say whether a path is ignored fails the run even if nothing else is wrong. The
/// commit holds `link/` as a directory, so its reference resolves. The working tree then has a link
/// in its place, and Git refuses to look through it.
#[test]
fn a_refused_message_ignore_batch_fails_a_commit_that_has_nothing_else_wrong() {
    let history = History::new("commit-message-refused-alone");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    history.commit("A subject line\n\nIt adds `path@tiny@link/data.txt`.\n");
    std::fs::remove_dir_all(history.dir.join("link")).expect("the directory");
    link_dir("docs", history.dir.join("link"));
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("1 commit, 0 passed, 1 failed"), "{stdout}");
    assert_eq!(
        stdout.trim_end().lines().last(),
        Some("FAILED: 1 finding above"),
        "{stdout}"
    );
}

/// The reference is right in its own commit and is refused because a later commit made the
/// directory a link. See `issue@model@a-path-git-reads-as-a-pathspec-stops-the-run-or-misreads`.
#[test]
fn a_span_correct_in_its_commit_and_refused_through_the_tip_s_link_names_no_reword() {
    let history = History::new("commit-message-tip-link");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write("link/data.txt", "data\n");
    history.commit("A file is added\n\nIt adds `path@tiny@link/data.txt`.\n");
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
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
}

/// A commit whose manifest does not load fails the run, and the next commit is still judged. A run
/// that passed over it would leave its message unread and exit 0.
#[test]
fn a_commit_whose_manifest_does_not_load_fails_the_run_and_the_next_one_is_judged() {
    let history = History::new("commit-premigration");
    tiny_project(&history, true);
    let base = history.commit("The project is created\n");
    history.commit("A commit from before the manifest was migrated\n");
    tiny_project(&history, false);
    history.commit("The manifest is migrated\n\nIt records `design@tiny@tiny-anchor`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// An index without a manifest is refused with the repair that fits, staging it.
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

/// The findings of a commit's tree and of its message are printed, which no other test of this file
/// would notice. The commit after it passes.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-middle-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    history.remove("docs/note.md");
    history.commit("The note leaves\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for cited in ["no-such-decision", "no-such-message-ref"] {
        assert!(
            stdout.contains(&format!("`design@tiny@{cited}`")),
            "{stdout}"
        );
    }
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
}

/// A last commit whose tree stops the run before the last phase fails like any other.
#[test]
fn a_last_commit_whose_tree_stops_before_the_last_phase_fails_and_its_message_is_unjudged() {
    let history = History::new("commit-stopped-last");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    // The decision is defined in a file that is not UTF-8, so its reference in the message would
    // dangle. The message is right, and the tree is what is wrong.
    history.write_bytes(
        "docs/new.md",
        b"# New\n\n## A new decision `subject:new-one`\n\ncaf\xe9\n",
    );
    history.commit("Adds `design@tiny@new-one`\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// The last commit of the range is judged like every other.
#[test]
fn a_last_commit_whose_tree_fails_is_a_finding_of_the_run() {
    let history = History::new("commit-head-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    history.commit("A note is added\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
}

/// A HEAD checked out inside the range is judged like any other commit.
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
    let verdict = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(verdict.starts_with("FAILED"), "{verdict}");
}

/// A last commit whose manifest does not load fails the run like any other.
#[test]
fn a_last_commit_whose_manifest_does_not_load_is_a_finding_of_the_run() {
    let history = History::new("commit-last-unloadable");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A subject line\n\nIt records `design@tiny@tiny-anchor`.\n");
    tiny_project(&history, true);
    history.commit("The manifest goes back to a shape this tool refuses\n");
    // The working tree gets a manifest that loads, since the binary finds its project by reading
    // one. The last commit keeps the bad one.
    tiny_project(&history, false);

    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    let last = stdout.trim_end().lines().last().expect("a verdict line");
    assert!(last.starts_with("FAILED"), "{last}");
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

/// What each lookup answers is tested in `path@testing@tests/lookups.rs` without the program. Here the
/// program passes every option on and prints the whole answer. It exits 1 if a search or a reference
/// finds nothing, and prints no answer beside a refusal.
#[test]
fn the_lookups_print_their_answers_and_exit_by_them() {
    let sandbox = Sandbox::new("lookups", "dirhome");
    let grouped = "issue@dirhome@a-grouped-entry";
    let (rows, err, code) = sandbox.run(&["list", "issue", "--group", "housekeeping"]);
    assert_eq!((code, err.as_str()), (0, ""), "{rows}");
    assert!(
        rows.contains(grouped) && rows.ends_with(" in all\n"),
        "{rows}"
    );
    let kind = rows.lines().next().expect("the kind of the entry");
    for args in [
        &["--kind", kind, "--in", "dirhome", "a-grouped-entry"][..],
        &["a-grouped-entry", "--in", "dirhome"],
    ] {
        let (out, err, code) = sandbox.run(&[&["list", "issue"], args].concat());
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(
            out.starts_with(&format!("in docs/open-issues/\n{kind}\n  {grouped}  "))
                && out.ends_with("\n1 in all\n"),
            "{out}"
        );
    }
    // The name of a component among the words brings a note, which is no part of the answer.
    let (none, err, code) = sandbox.run(&["list", "issue", "dirhome", "zzz"]);
    assert_eq!((code, none.as_str()), (1, "(no entry)\n"), "{err}");
    assert!(
        err.starts_with("note: ") && err.contains("`--in dirhome`"),
        "{err}"
    );
    let (map, err, code) = sandbox.run(&["list"]);
    assert_eq!((code, err.as_str()), (0, ""), "{map}");
    assert!(map.contains("\n\nPlaces inside a component: "), "{map}");

    let absent = "design@dirhome@no-such-entry";
    let (both, err, code) = sandbox.run(&["show", absent, "design@dirhome@dir-anchor"]);
    assert_eq!((code, err.as_str()), (1, ""), "{both}");
    let second = sandbox.show("design@dirhome@dir-anchor");
    assert_eq!(both, format!("{absent} resolves to nothing\n\n{second}"));
    let (none, err, code) = sandbox.run(&["show", "not-a-reference"]);
    assert_eq!((code, none.as_str()), (2, ""), "{err}");
    assert!(
        err.starts_with("error: not-a-reference is not a reference"),
        "{err}"
    );

    sandbox.write(
        "docs/open-issues/a-long-thing.md",
        "---\nkind: task\n---\n# A long thing\n\nIt is long.\n\n## Supplement\n\nMaterial.\n",
    );
    sandbox.write(
        "docs/design/README.md",
        "# Map\n\n- `design-area@dirhome@one-subject`\n- `design-area@dirhome@marked`\n",
    );
    sandbox.write(
        "docs/design/marked.md",
        "# Marked\n\n## One `subject:one-marked`\n\n### Careful `tag:warning`\n\nA body.\n",
    );
    sandbox.stage();
    let (cut, err, code) =
        sandbox.run(&["show", "--without-supplement", "issue@dirhome@a-long-thing"]);
    assert_eq!((code, err.as_str()), (0, ""), "{cut}");
    assert!(
        cut.contains("omitted: 1 words") && !cut.contains("Material."),
        "{cut}"
    );
    let tagged = ["show", "register@dirhome@design", "--tag", "warning"];
    let (headings, err, code) = sandbox.run(&tagged);
    assert_eq!((code, err.as_str()), (0, ""), "{headings}");
    assert!(
        headings.contains("Careful") && !headings.contains("A body."),
        "{headings}"
    );
    let (bodies, err, code) = sandbox.run(&[&tagged[..], &["--bodies"]].concat());
    assert_eq!((code, err.as_str()), (0, ""), "{bodies}");
    assert!(
        bodies.starts_with(&headings) && bodies.contains("A body."),
        "{bodies}"
    );

    let (ids, err, code) = sandbox.run(&["id", "one-marked", "not-taken"]);
    assert_eq!((code, err.as_str()), (1, ""), "{ids}");
    assert_eq!(
        ids,
        "one-marked  design@dirhome@one-marked\nnot-taken   free\n"
    );
    let (_, err, code) = sandbox.run(&["id", "not-taken"]);
    assert_eq!((code, err.as_str()), (0, ""));
}

/// `cargo klarch model | head` is how one looks for a citation. When `head` closes the pipe the run
/// must end without a panic, per `design@knowledge-architect@output-nobody-reads`.
///
/// Several crates hold a copy of the function that writes, and each copy needs such a test. This
/// one and the next cover the copy of `check`.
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

/// A failing `check` whose report nobody received exits 2 and not 1, per
/// `design@cli@exit-code-ladder`.
#[test]
fn a_closed_stdout_ends_a_failing_check_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["check"])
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

/// This covers the copy of `query`.
#[test]
fn a_closed_stdout_ends_a_command_over_the_record_with_exit_2() {
    let project = project("planted");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = Command::new(klarch())
        .args(["list"])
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

/// `generate` refuses over an incomplete model, here of a project that stops in phase 2.
#[test]
fn index_over_an_incomplete_model_refuses_and_writes_nothing() {
    let sandbox = Sandbox::new("index-refuses", "unsound");
    let (out, err, code) = sandbox.run(&["generate"]);
    assert_eq!(code, 2, "stdout:\n{out}\nstderr:\n{err}");
    assert!(err.contains("the model is incomplete"), "{err}");
    assert!(err.contains("Nothing was answered or written."), "{err}");
}

/// `--version` answers outside a project too, so a session can ask which checker ran without
/// reading the project's pin.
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

/// With nothing to fix, `check --fix` prints exactly what `check` prints, without a header of its
/// own.
#[test]
fn check_fix_with_nothing_to_fix_is_a_plain_check() {
    let sandbox = Sandbox::new("fix-nothing", "minimal");
    let plain = sandbox.run(&["check"]);
    let fixed = sandbox.run(&["check", "--fix"]);
    assert_eq!(plain.2, 0, "{}{}", plain.0, plain.1);
    assert_eq!(fixed, plain);
}

/// `commits` judges history, so it takes no `--fix`.
#[test]
fn commits_takes_no_fix() {
    let (_, err, code) = run("minimal", &["commits", "--fix", "HEAD"]);
    assert_eq!(code, 2, "{err}");
}

/// `check --fix` refuses to write through a symbolic link, which here leads out of the project.
#[test]
fn check_fix_refuses_a_symlinked_destination_and_writes_nothing() {
    let sandbox = stale_page("fix-symlink");
    let outside = sandbox.outside("outside.md");
    std::fs::write(&outside, "outside the project\n").expect("a file outside the project");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    // After the manifest, since writing one publishes the page again.
    std::fs::remove_file(sandbox.path(FIX_PAGE)).expect("the page is removed");
    link_file(&outside, sandbox.path(FIX_PAGE));
    sandbox.stage();
    let (out, err, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("symlink"), "{err}");
}

/// The walk reads a file whether or not it is committed. So a note above the verdict names the
/// files with findings that Git does not track, and says to repair one that belongs to the project.
#[test]
fn a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it() {
    // Each finding is an unanchored path into `docs/`, a directory the mock holds.
    let sandbox = Sandbox::seeded("untracked-note", "core", &[("tracked.md", "`docs/a`\n")]);
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    assert!(!out.contains("untracked:"), "{out}");

    // Written after the copy was staged, so git does not track it.
    sandbox.write("scratch.md", "`docs/c`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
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

/// A finding without a line, from a run stopped in phase 2, gets the note too. A line break in the
/// name is escaped, so the note stays one line.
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
        assert!(out.lines().any(|l| l == note), "{out}");
    }
}

/// Writes the copy's `checker-version` as `value`, or removes the line if `value` is empty.
/// `Sandbox::write` would pin this binary's version instead.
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

/// Each reason to refuse a pin has a message of its own, per
/// `design@check@installed-binary-version-check`.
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

/// A command that only reads complains about the missing key too, and not `check` alone.
#[test]
fn a_manifest_without_the_key_refuses_every_command() {
    let sandbox = Sandbox::new("pin-absent", "minimal");
    pin_copy_to(&sandbox, "");
    for args in [
        &["check"][..],
        &["show", "design@minimal@nothing"],
        &["model"],
    ] {
        let err = sandbox.refusal(args);
        assert!(
            err.contains("[project] checker-version is absent"),
            "{args:?}: {err}"
        );
    }
}

/// `setup` over a project that pins another version refuses before it writes anything.
#[test]
fn setup_refuses_another_version_and_writes_nothing() {
    let sandbox = Sandbox::new("pin-install", "minimal");
    pin_copy_to(&sandbox, "0.0.1");
    let before = tree_bytes(&sandbox.dir);
    let (out, err, code) = sandbox.run(&["setup", "--apply"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(
        err.contains("newer than the 0.0.1 the manifest pins"),
        "{err}"
    );
    assert_eq!(before, tree_bytes(&sandbox.dir));
}

/// Over a second checkout that also pins another version, the message names the checkout and not
/// the version.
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
    let why = sandbox.refusal(&["check"]);
    assert!(why.contains("built from another checkout"), "{why}");
    assert!(!why.contains("the manifest pins"), "{why}");
}

/// A manifest written for a later version can hold a key this one does not know. The reader has to
/// learn that the program is too old, and not only that a field is wrong.
#[test]
fn a_manifest_of_a_later_version_is_refused_by_its_version_first() {
    let sandbox = Sandbox::new("pin-later", "minimal");
    let manifest = std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).unwrap();
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replacen("[project]\n", "[project]\nfrom-the-future = true\n", 1),
    );
    pin_copy_to(&sandbox, "99.0.0");
    let err = sandbox.refusal(&["check"]);
    let version = err.find("older than the 99.0.0 the manifest pins");
    let field = err.find("unknown field `from-the-future`");
    assert!(version.is_some() && version < field, "{err}");
}

/// These commands can write, and a test that runs one in its own process would otherwise change this
/// checkout. If one of them went back to the working directory, its refusal would name another
/// place. The files called Cargo.toml make `init` refuse in both.
#[test]
fn a_command_that_writes_starts_from_the_given_directory() {
    let outside = tempfile::TempDir::with_prefix("klarch-given-").unwrap();
    let dir = outside.path();
    std::fs::write(dir.join("Cargo.toml"), "").unwrap();
    for args in [
        &["history", "backups"][..],
        &["mutate", "restore"],
        &["init", "Cargo.toml", "--name", "demo"],
    ] {
        let why = refusal_in(dir, args);
        assert!(why.contains(dir.to_str().unwrap()), "{args:?}: {why}");
    }
    let sandbox = Sandbox::new("given", "core");
    let why = sandbox.refusal(&["new-component", ".git/part", "--description", "A part"]);
    assert!(why.contains("`.git/part` lies in a git directory"), "{why}");
    // Outside a project `history` runs without a manifest, and would not look at the pin.
    pin_copy_to(&sandbox, "0.0.1");
    let why = sandbox.refusal(&["history", "backups"]);
    assert!(why.contains("0.0.1"), "{why}");
}

/// Someone makes a trial repository inside a project, and the search for a manifest finds the
/// project around it. `check --fix` once wrote there, and `commits` said PASSED about the newest
/// commit of that project, per `design@cli@a-manifest-above-the-work-tree-is-another-repository-s`.
#[test]
fn no_command_acts_on_the_project_around_another_repository() {
    let sandbox = Sandbox::new("around", "core");
    sandbox.git(&["commit", "-qm", "the project"]);
    let trial = sandbox.path("trial");
    std::fs::create_dir(&trial).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let before = tree_bytes(&sandbox.dir);
    for args in [
        &["check", "--fix"][..],
        &["commits"],
        &["generate"],
        &["setup", "--apply"],
        &["new-component", "part", "--description", "A part"],
        &["show", "register@goal"],
        &["transcript", "list"],
        &["worktree", "list"],
    ] {
        for dir in [&trial, &trial.join(".git")] {
            let (out, err, code) = run_in(dir, args);
            assert_eq!(code, 2, "{args:?} in {dir:?}: {out}{err}");
            assert!(err.contains("another Git work tree"), "{args:?}: {err}");
            assert_eq!(out, "", "{args:?}");
        }
    }
    assert_eq!(before, tree_bytes(&sandbox.dir));
    // A hook sets this variable, and Git is then not asked which repository this is.
    let (out, err, code) = run_with_env(
        &trial.join(".git"),
        &["check", "--fix"],
        &[("GIT_INDEX_FILE", Path::new("index"))],
    );
    assert_eq!(code, 2, "{out}{err}");
    assert_eq!(before, tree_bytes(&sandbox.dir));

    // The project's own `.git` directory belongs to no other repository. The trial goes first, since
    // no lookup answers while Git lists a repository whose files nobody reads.
    std::fs::remove_dir_all(&trial).unwrap();
    let (out, err, code) = run_in(&sandbox.path(".git"), &["show", "register@goal"]);
    assert_eq!(code, 0, "{out}{err}");
}

/// The manifest around a trial repository can be one this version cannot read. It is another
/// repository's, so it stops nothing here and its errors are not the reader's to repair.
#[test]
fn an_unreadable_manifest_around_another_repository_does_not_matter_there() {
    let sandbox = Sandbox::new("around-unreadable", "core");
    std::fs::write(sandbox.path("knowledge-architect.toml"), "[project\n").unwrap();
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let trial = sandbox.path("trial");
    let (out, err, code) = run_in(&trial, &["history", "backups"]);
    assert_eq!(code, 0, "{out}{err}");
    let (out, err, code) = run_in(&trial, &["check"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("another Git work tree"), "{err}");
    // In the project itself the manifest is what has to be repaired.
    let (out, err, code) = sandbox.run(&["history", "backups"]);
    assert_eq!(code, 2, "{out}{err}");
    assert!(err.contains("TOML parse error"), "{err}");
}

/// Set when [`locate_refuses_the_project_around_another_repository`] starts this test executable.
const LOCATE_CHILD: &str = "KNOWLEDGE_ARCHITECT_BINARY_TEST_LOCATE_CHILD";

/// Not a test of its own. [`locate_refuses_the_project_around_another_repository`] starts it.
#[test]
fn locate_child_entry() {
    if std::env::var_os(LOCATE_CHILD).is_some() {
        match knowledge_architect::cli::locate() {
            Ok(manifest) => println!("located {}", manifest.root().display()),
            Err(why) => println!("refused {why}"),
        }
    }
}

/// A project's own command finds its project with `cli::locate`. It would otherwise work on the
/// project around a trial repository. `locate` reads the working directory of its process, so it
/// runs in one of its own.
#[test]
fn locate_refuses_the_project_around_another_repository() {
    let sandbox = Sandbox::new("locate-around", "core");
    std::fs::create_dir(sandbox.path("trial")).unwrap();
    sandbox.git(&["init", "-q", "trial"]);
    let located = |dir: &Path| {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "locate_child_entry", "--nocapture"])
            .env(LOCATE_CHILD, "1")
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let project = located(&sandbox.path("docs"));
    assert!(project.contains("located "), "{project}");
    let trial = located(&sandbox.path("trial"));
    assert!(trial.contains("refused the nearest project is"), "{trial}");
    assert!(trial.contains("another Git work tree"), "{trial}");
}

/// A commit made through `Sandbox::git` carries the sandbox's identity, so no test depends on the
/// machine having one.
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

/// As a pre-commit hook, `check --staged` has to judge the index that the commit records. Git names
/// it in `GIT_INDEX_FILE`. It is `.git/index` for a commit of what is staged, and a lock file for
/// `commit -a` and `commit <paths>`, which leave `.git/index` with what was staged before. In a
/// linked worktree Git gives the hook `GIT_DIR` too.
///
/// The forms of `git commit` that this test runs are those we cover. See
/// `design@git@index-file-variable-kept`.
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
    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`, and Git runs
    // a script there without one.
    let make_executable = |_script: &Path| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(_script, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
    };
    make_executable(&hook);
    // The hooks directory is named on the command line, so a machine's own `core.hooksPath` decides
    // nothing here. It lies inside the project, so it is ignored before the hook runs. The walk
    // would read an untracked file.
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

    // `commit` of a staged dangling reference. The hook reads `.git/index`.
    sandbox.write("README.md", &dangling);
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged"]);
    assert!(!passed, "the hook refuses the staged tree: {out}");
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit -a` of a sound working tree over that index. The hook reads the lock file, so the
    // commit is made.
    sandbox.write("README.md", &format!("{readme}\nOne more sentence.\n"));
    let (passed, out) = commit(&["-a", "-m", "sound"]);
    assert!(
        passed,
        "the hook passes the tree `commit -a` records: {out}"
    );

    // `commit -a` of a dangling reference over a sound index. A hook that read `.git/index` would
    // pass it.
    sandbox.write("README.md", &dangling);
    let (passed, out) = commit(&["-a", "-m", "unstaged"]);
    assert!(
        !passed,
        "the hook refuses the tree `commit -a` records: {out}"
    );
    assert!(out.contains("no-such-entry"), "{out}");

    // `commit <paths>` has a lock file of its own too.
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

    sandbox.write("README.md", &format!("{readme}\nA staged sentence.\n"));
    sandbox.git(&["add", "README.md"]);
    let (passed, out) = commit(&["-m", "staged, sound"]);
    assert!(passed, "the hook passes the staged tree: {out}");

    // The same with a message from `-F` or from the editor, without `-q`, and with `--` before the
    // paths.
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

    // A linked worktree, where Git also gives the hook `GIT_DIR`.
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

/// The checker asks Git about the repository that the project's directory lies in, whatever
/// repository the caller's environment names. See `design@git@repository-variables-dropped`.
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

/// An index with an unmerged path is refused, and the message names the path once.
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
    // The merge has to conflict, so `git_command` runs it, which does not require success. It also
    // gives the sandbox's identity, without which the merge would not start.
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

/// `generate --staged` stages nothing if the index is locked or the staged tree has a finding in
/// phases 1 to 3, per `design@check@index-staged-write`.
#[test]
fn index_staged_refuses_with_the_index_unchanged() {
    let sandbox = handbook_project("index-staged-refused");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);

    let lock = sandbox.path(".git/index.lock");
    std::fs::write(&lock, "").expect("a held lock");
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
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

    // A staged submodule stops the staged tree in phase 2, per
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
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("the staged model is incomplete"),
        "{stderr}"
    );
}

/// `check --fix` refuses if the index differs from HEAD and the working tree and the staged tree
/// need different generated files. It names each file and both repairs.
#[test]
fn fix_refuses_where_the_two_trees_need_different_generated_files() {
    let sandbox = handbook_project("fix-differs");
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
    sandbox.write(FIX_SOURCE, "# Measure, staged, then edited again\n");
    let (out, stderr, code) = sandbox.run(&["check", "--fix"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains(&format!(
            "these generated files would differ between the working tree and the staged tree: \
             {FIX_PAGE}\n"
        )),
        "{stderr}"
    );
    assert!(stderr.contains("generate --staged, then"), "{stderr}");
    assert!(
        stderr.contains("to fix the working tree as a whole"),
        "{stderr}"
    );
}

/// clap refuses `--fix` with `--staged`, even where there is no project.
#[test]
fn fix_with_staged_is_refused_before_anything_is_read() {
    let nowhere = tempfile::TempDir::with_prefix("klarch-nowhere-").expect("a scratch directory");
    let (out, stderr, code) = run_in(nowhere.path(), &["check", "--fix", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains("cannot be used with"), "{stderr}");
}

/// A `[walk]` row hides this page, so no finding tells that something else is staged in its place.
/// `generate --staged` has to notice a submodule, a symbolic link or a directory by itself.
#[test]
fn index_staged_refuses_a_destination_staged_as_another_kind_of_entry() {
    let sandbox = handbook_project("index-staged-kinds");
    let manifest =
        std::fs::read_to_string(sandbox.path("knowledge-architect.toml")).expect("the manifest");
    sandbox.write(
        "knowledge-architect.toml",
        &manifest.replace(
            "skip-files = [\"notes/generated.md\"]",
            &format!("skip-files = [\"notes/generated.md\", \"{FIX_PAGE}\"]"),
        ),
    );
    commit_all(&sandbox, "the base");
    sandbox.write(FIX_SOURCE, "# Measure, staged\n");
    sandbox.git(&["add", FIX_SOURCE]);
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
            &format!("{mode},{head},{FIX_PAGE}"),
        ]);
        let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
        assert_eq!(code, 2, "mode {mode}: {out}{stderr}");
        assert!(
            stderr.contains("is staged as a symlink or a gitlink"),
            "{stderr}"
        );
    }

    // A directory in the index at the generated path.
    sandbox.git(&["rm", "-q", "-f", "--cached", FIX_PAGE]);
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
        &format!("100644,{blob},{FIX_PAGE}/note.txt"),
    ]);
    let (out, stderr, code) = sandbox.run(&["generate", "--staged"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(stderr.contains(&format!("blocks {FIX_PAGE}")), "{stderr}");
}

/// The same refusal as for the other linked crates, for the checker's own library.
#[test]
fn a_copy_of_the_checker_s_library_is_refused() {
    let sandbox = Sandbox::seeded(
        "foreign-check",
        "minimal",
        &[(
            "crates/knowledge/check/Cargo.toml",
            "[package]\nname = \"knowledge-architect-check\"\n",
        )],
    );
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 2, "{out}{stderr}");
    assert!(
        stderr.contains("its `knowledge-architect-check` was compiled"),
        "{stderr}"
    );
}

#[test]
fn check_fix_with_staged_is_refused_in_a_tree_it_leaves_as_it_was() {
    let sandbox = Sandbox::new("refused-fix-staged", "minimal");
    refused_with_an_untouched_tree(&sandbox, &["check", "--fix", "--staged"]);
}

/// The shipped commands, so the walk below needs no list of them.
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

/// Covers every command that the binary declares, a new one included. An argument it does not know
/// is refused and the project stays as it was, per `design@cli@arguments-parse-through-clap`.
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

/// `cli::run` has to pass the checker directories on to `show`. A reference in a string there is
/// data and not a citation, per `design@check@checker-source-literals-are-data`. The binary's own
/// directories lie outside every sandbox, so this calls the library. A path at `elsewhere` is found
/// only if a passage cites it, so the exit code says whether the string counted.
#[test]
fn run_hands_show_the_checker_directories() {
    let sandbox = Sandbox::new("run-checker-show", "minimal");
    let reference = "path@elsewhere@other/a.rs";
    sandbox.write("tool/src/lib.rs", &a_tool_citing(reference));
    sandbox.stage();
    let show = |checker: &[&Path]| {
        let command = knowledge_architect::klarch::parse(["klarch", "show", reference]);
        let command = command.expect("a command");
        knowledge_architect::cli::run(command, &sandbox.manifest(), checker, &mut [])
            .expect("show runs")
    };
    assert_eq!(show(&[]), ExitCode::SUCCESS);
    assert_eq!(show(&[&sandbox.path("tool")]), ExitCode::FAILURE);
}

/// If the working directory is gone, the error says that this is what could not be read. The test
/// is for Linux, where a program can start in a removed directory and then fails to ask for its
/// path, per `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
#[test]
fn a_working_directory_that_is_gone_is_exit_two_naming_it() {
    let scratch = tempfile::TempDir::with_prefix("klarch-gone-cwd-").expect("a scratch directory");
    let dir = scratch.path().join("gone");
    std::fs::create_dir(&dir).expect("the directory");
    // The shell enters the directory, removes it and starts the binary there.
    let out = Command::new("sh")
        .arg("-c")
        .arg("cd \"$1\" && rmdir \"$1\" && exec \"$2\" list")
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
