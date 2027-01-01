//! What the program prints, how it exits, and which arguments it takes.

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::support::fixtures::*;
use crate::support::{
    a_tool_citing, klarch, project, refused_with_an_untouched_tree, run_in, Sandbox,
};
use crate::{checkout, linked_crates};

/// Stdout, stderr and the exit code of one run in a fresh copy of the mock `name`.
fn run(name: &str, args: &[&str]) -> (String, String, i32) {
    let project = project(name);
    project.run(args)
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
    assert!(
        out.ends_with("\nPASSED: no findings in the structure of the project and its record\n"),
        "{out}"
    );
}

/// The checker reads the strings of its own source as data. The line `checker source:` shows a
/// contributor which directories that covers, per
/// `design@check@checker-directories-are-compiled-in`.
#[test]
fn the_binary_names_the_checker_s_directories_and_counts_the_files_under_them() {
    let (code, out) = check(checkout());
    assert_ne!(code, 2, "the check ran: {out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("checker source: "))
        .unwrap_or_else(|| panic!("no checker-source line in {out}"));
    let listing = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(checkout())
        .output()
        .expect("git lists the checkout");
    let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
    let count = |dir: &str| {
        listing
            .lines()
            .filter(|l| l.starts_with(dir) && l.ends_with(".rs") && !l.contains("/tests/projects/"))
            .count()
    };
    let (dirs, files) = line
        .strip_prefix("checker source: ")
        .and_then(|rest| rest.strip_suffix(" file(s) with string literals read as data"))
        .and_then(|rest| rest.rsplit_once(", "))
        .unwrap_or_else(|| panic!("directories and a count: {line}"));
    let mut named: Vec<&str> = dirs.split(", ").collect();
    named.sort_unstable();
    let mut linked: Vec<String> = linked_crates().into_iter().map(|(_, dir)| dir).collect();
    linked.sort_unstable();
    assert_eq!(named, linked);
    let counts: Vec<usize> = named.iter().map(|dir| count(&format!("{dir}/"))).collect();
    assert!(counts.iter().all(|n| *n > 0), "{counts:?}");
    assert_eq!(files, counts.iter().sum::<usize>().to_string());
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

/// Which commits fail and why is compared as values in `path@testing@tests/check_outcome.rs`. Here a
/// run with a commit that passes and one that fails prints its counts, the findings of the tree and
/// of the message, and the verdict last.
#[test]
fn a_failing_tree_is_a_finding_and_its_message_is_still_judged() {
    let history = History::new("commit-last-fails");
    tiny_project(&history, false);
    let base = history.commit("The project is created\n");
    history.commit("A first change\n");
    history.write(
        "docs/note.md",
        "# A note\n\nIt names `design@tiny@no-such-decision`.\n",
    );
    history.commit("A note is added\n\nIt names `design@tiny@no-such-message-ref`.\n");
    let (stdout, stderr, code) = history.run(&["commits", &format!("{base}..HEAD")]);
    assert_eq!(code, 1, "{stdout}{stderr}");
    for cited in ["no-such-decision", "no-such-message-ref"] {
        assert!(
            stdout.contains(&format!("`design@tiny@{cited}`")),
            "{stdout}"
        );
    }
    assert!(stdout.contains("2 commits, 1 passed, 1 failed"), "{stdout}");
    assert!(stdout.ends_with("\nFAILED: 2 findings above\n"), "{stdout}");
}

#[test]
fn an_empty_range_is_a_pass_that_says_it_judged_nothing() {
    let history = History::new("commit-empty");
    tiny_project(&history, false);
    history.commit("The project is created\n");
    let (stdout, stderr, code) = history.run(&["commits", "HEAD..HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.contains("no commit is in range HEAD..HEAD"),
        "{stdout}"
    );
    assert!(
        stdout.ends_with("\nPASSED: no findings since no commit is in range\n"),
        "{stdout}"
    );
}

/// The verdict is often read or copied alone, per `design@check@meaning-of-a-pass`.
#[test]
fn a_pass_of_commits_says_what_it_judged() {
    let history = History::new("commit-pass");
    tiny_project_with_base(&history);
    history.commit("The project is created\n");
    history.git(&["tag", "base"]);
    let (stdout, stderr, code) = history.run(&["commits", "HEAD"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(
        stdout.ends_with(
            "\nPASSED: no findings in the form and citations of the messages and of the newest \
             commit's files\n"
        ),
        "{stdout}"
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
    let (cited, err, code) = sandbox.run(&[
        "show",
        "--references-only",
        "issue@dirhome@a-long-thing",
        "design@dirhome@one-marked",
    ]);
    assert_eq!((code, err.as_str()), (0, ""), "{cited}");
    assert!(
        cited.contains("issue@dirhome@a-long-thing  docs/open-issues/")
            && cited.contains("design@dirhome@one-marked  docs/design/marked.md:3")
            && !cited.contains("A body."),
        "{cited}"
    );
    // The words can come in one argument or in several.
    for words in [&["long", "material"][..], &["long material"]] {
        let (found, err, code) = sandbox.run(&[&["search", "--limit", "1", "--"], words].concat());
        assert_eq!((code, err.as_str()), (0, ""), "{found}");
        assert!(
            found.contains("the closest 1 of ")
                && found.contains("\n  issue@dirhome@a-long-thing  A long thing\n"),
            "{found}"
        );
    }
    let (found, err, code) = sandbox.run(&["search", "--phrase", "it", "is long"]);
    assert_eq!((code, err.as_str()), (0, ""), "{found}");
    assert!(
        found.starts_with("docs/open-issues/a-long-thing.md:6  issue@dirhome@a-long-thing\n"),
        "{found}"
    );
    for args in [&["search", "qqqq"][..], &["search", "--phrase", "qqqq"]] {
        let (none, err, code) = sandbox.run(args);
        assert_eq!((code, err.as_str()), (1, ""), "{none}");
        assert!(!none.is_empty());
    }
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
/// must end without a panic, per `design@knowledge-architect@output-nobody-reads`. It exits 2 even
/// if `check` found something, since nobody received the report, per `design@cli@exit-code-ladder`.
///
/// Several crates hold a copy of the function that writes, and each copy needs such a test. `model`
/// and `check` use the copy of the checker, and `list` that of `query`.
#[test]
fn a_closed_stdout_ends_the_run_quietly_with_exit_2() {
    // Over "planted", `list` would also warn of the broken citations.
    for (command, name) in [
        ("model", "planted"),
        ("check", "planted"),
        ("list", "minimal"),
    ] {
        let project = project(name);
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        let out = Command::new(klarch())
            .arg(command)
            .current_dir(&project.dir)
            .stdout(writer)
            .output()
            .expect("the binary runs");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{command}: {stderr}");
        // `model` prints its counts to stderr. Nothing may report the closed pipe.
        let expected = if command == "model" { 1 } else { 0 };
        assert_eq!(stderr.lines().count(), expected, "{command}: {stderr}");
        assert!(!stderr.contains("Broken pipe"), "{command}: {stderr}");
    }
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

/// The note on untracked files stands between the findings and the verdict, which stays last. Which
/// files it names is compared as values in `path@testing@tests/check_outcome/check_phases.rs`.
#[test]
fn a_finding_in_an_untracked_file_is_followed_by_a_note_naming_it() {
    // Written after the copy was staged, so Git does not track it. The finding is an unanchored path
    // into `docs/`, a directory the mock holds.
    let sandbox = Sandbox::new("untracked-note", "core");
    sandbox.write("scratch.md", "`docs/c`\n");
    let (out, stderr, code) = sandbox.run(&["check"]);
    assert_eq!(code, 1, "{out}{stderr}");
    let finding = out.find("scratch.md:1").expect("the finding");
    let note = out
        .find("\n1 file above is untracked: scratch.md\n")
        .expect("a note naming the untracked file");
    assert!(finding < note, "{out}");
    assert!(out.ends_with("\nFAILED: 1 finding above\n"), "{out}");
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
