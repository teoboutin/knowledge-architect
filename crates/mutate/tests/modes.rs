//! The `run` and `restore` modes, each in a process of its own, since only a process can be killed.
//!
//! The crate has no binary. Each run starts this test executable again, and `child_entry` does there
//! what a maintenance binary would do.
//!
//! Every test works in a git repository of its own in the temporary directory. The command under `--`
//! is never `cargo`, which would rebuild the workspace inside a test and contend for the same target
//! directory.

mod links;
mod live;

use links::{link_dir, link_file};
use live::Live;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Sandbox {
    dir: tempfile::TempDir,
}

impl Sandbox {
    fn new(tag: &str) -> Self {
        let dir = tempfile::TempDir::with_prefix(format!("klarch-mutate-modes-{tag}-"))
            .expect("creating the sandbox");
        // The record lives in the git directory.
        let init = Command::new("git")
            .args(["init", "-q", "."])
            .current_dir(dir.path())
            .status()
            .expect("running git init");
        assert!(init.success(), "git init");
        Sandbox { dir }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, rel: &str, content: &str) -> PathBuf {
        let p = self.root().join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("creating a parent directory");
        }
        fs::write(&p, content).expect("writing a sandbox file");
        p
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root().join(rel)).expect("reading a sandbox file")
    }

    /// Runs a mode in the sandbox. Returns (success, stdout and stderr together).
    fn run(&self, args: &[&str]) -> (bool, String) {
        let (ok, text, _) = self.run_coded(args);
        (ok, text)
    }

    /// The same with the exit code, since success alone cannot tell 1 from 2.
    fn run_coded(&self, args: &[&str]) -> (bool, String, i32) {
        let out = child(self.root(), args)
            .output()
            .expect("running the child");
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        (out.status.success(), text, out.status.code().unwrap_or(-1))
    }

    fn record(&self) -> PathBuf {
        self.root().join(".git/knowledge-architect-mutate")
    }
}

const FILE: &str = "src/f.rs";
const BODY: &str = "line1\nline2\nSITE\nline4\nline5\n";

#[test]
fn a_clean_run_restores_the_file_and_leaves_no_record() {
    let s = Sandbox::new("clean");
    s.write(FILE, BODY);
    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--",
        "true",
    ]);
    assert!(ok, "{out}");
    assert!(out.contains("mutation applied"), "{out}");
    assert!(out.contains("SURVIVED"), "{out}");
    assert_eq!(s.read(FILE), BODY, "the file must come back byte-exact");
    assert!(!s.record().exists(), "no record may be left behind");
}

#[test]
fn a_failing_command_reads_as_caught() {
    let s = Sandbox::new("caught");
    s.write(FILE, BODY);
    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "false",
    ]);
    assert!(ok, "{out}");
    assert!(out.contains("caught"), "{out}");
    assert_eq!(s.read(FILE), BODY);
}

#[test]
fn an_absolute_target_is_refused() {
    let s = Sandbox::new("abs");
    let outside = s.write("outside.txt", "outside\n");
    let (ok, out) = s.run(&[
        "run",
        "--file",
        outside.to_str().expect("utf-8 path"),
        "--replace",
        "outside",
        "--with",
        "INSIDE",
        "--",
        "true",
    ]);
    assert!(!ok, "{out}");
    assert!(out.contains("absolute path"), "{out}");
    assert_eq!(s.read("outside.txt"), "outside\n");
}

#[test]
fn a_symlinked_target_is_refused() {
    let s = Sandbox::new("symlink");
    s.write("real.txt", "real\n");
    link_file(s.root().join("real.txt"), s.root().join("link.txt"));
    let (ok, out) = s.run(&[
        "run",
        "--file",
        "link.txt",
        "--replace",
        "real",
        "--with",
        "MUT",
        "--",
        "true",
    ]);
    assert!(!ok, "{out}");
    assert!(out.contains("symlink"), "{out}");
    assert_eq!(s.read("real.txt"), "real\n");
}

/// A command that builds nothing must not take its baseline on the build of a previous mutant. The
/// probe here copies the file to `built`, and the command reads `built` alone.
#[test]
fn the_baseline_runs_the_build_probe_over_the_unmutated_tree() {
    let s = Sandbox::new("baseline-build");
    s.write(FILE, BODY);
    s.write("built", "a previous run's mutant, MUT\n");
    let (ok, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--build",
        &format!("cp {FILE} built"),
        "--",
        "grep",
        "-q",
        "SITE",
        "built",
    ]);
    assert!(ok, "{code}: {out}");
    assert!(out.contains("baseline: build probe:"), "{out}");
    assert!(out.contains(": caught"), "{out}");
    assert_eq!(s.read(FILE), BODY);
}

#[test]
fn a_build_probe_failing_over_the_unmutated_tree_refuses_the_run() {
    for probe in ["false", "no-such-program-of-this-test"] {
        let s = Sandbox::new("baseline-build-red");
        s.write(FILE, BODY);
        let (_, out, code) = s.run_coded(&[
            "run",
            "--file",
            FILE,
            "--replace",
            "SITE",
            "--with",
            "MUT",
            "--build",
            probe,
            "--",
            "true",
        ]);
        assert_eq!(code, 2, "{probe}: {out}");
        assert!(!out.contains("mutation applied"), "{probe}: {out}");
        assert_eq!(s.read(FILE), BODY);
        assert!(!s.record().exists());
    }
}

#[test]
fn a_failing_build_probe_reports_unmutatable_rather_than_caught() {
    let s = Sandbox::new("probe");
    s.write(FILE, BODY);
    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--build",
        "false",
        "--",
        "false",
    ]);
    assert!(ok, "{out}");
    assert!(out.contains("unmutatable here"), "{out}");
    assert!(
        !out.contains(": caught"),
        "a compile failure is not a caught mutation: {out}"
    );
    assert_eq!(s.read(FILE), BODY);
}

#[test]
fn without_a_build_probe_the_caught_verdict_says_what_it_cannot_tell() {
    let s = Sandbox::new("noprobe");
    s.write(FILE, BODY);
    let (_, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "false",
    ]);
    assert!(out.contains("No --build probe ran"), "{out}");
}

#[test]
fn a_command_that_edits_the_file_stops_the_restore_and_keeps_both_changes() {
    let s = Sandbox::new("edited");
    s.write(FILE, BODY);
    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'appended\\n' >> src/f.rs",
    ]);
    assert!(!ok, "an incomplete unwind must not exit 0: {out}");
    assert!(out.contains("no verdict, "), "{out}");
    assert!(!out.contains("SURVIVED"), "{out}");
    assert!(out.contains("Nothing has been written"), "{out}");
    let after = s.read(FILE);
    assert!(after.contains("MUT"), "the mutation stays: {after}");
    assert!(
        after.contains("appended"),
        "the concurrent edit stays: {after}"
    );
    assert!(
        s.record().join("pre-image").is_file(),
        "the pre-image must survive"
    );
}

#[test]
fn a_duplicated_region_does_not_discharge_the_record() {
    // The copy at the end is a second place where the patch fits, so `git apply --check` accepts it
    // while the mutant is still there. An early version dropped the record on that ground, and with it
    // the only copy of the original.
    let s = Sandbox::new("dup");
    let body: String = (1..=20).map(|n| format!("line {n}\n")).collect();
    let body = body.replace("line 10", "SITE");
    s.write(FILE, &body);
    s.write("copy.txt", &body);

    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "cat copy.txt >> src/f.rs",
    ]);
    assert!(!ok, "{out}");
    assert!(
        s.read(FILE).contains("MUT"),
        "the mutation is still applied"
    );
    assert!(
        s.record().join("pre-image").is_file(),
        "the pre-image must not be deleted while the mutation is live"
    );
}

#[test]
fn a_command_that_deletes_the_target_gets_the_pre_image_written_back() {
    let s = Sandbox::new("deleted");
    s.write(FILE, BODY);
    let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--", "rm", "src/f.rs"]));
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("no verdict, "), "{out}");
    assert!(out.contains("was gone"), "{out}");
    assert_eq!(
        s.read(FILE),
        BODY,
        "the file comes back rather than stranding the record"
    );
    assert!(!s.record().exists());
}

#[test]
fn a_second_run_is_refused_while_a_record_stands() {
    let s = Sandbox::new("second");
    s.write(FILE, BODY);
    s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'x\\n' >> src/f.rs",
    ]);
    assert!(s.record().exists(), "the first run leaves its record");

    let (ok, out) = s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "line1",
        "--with",
        "L1",
        "--no-baseline",
        "--",
        "true",
    ]);
    assert!(!ok, "{out}");
    assert!(out.contains("cannot claim"), "{out}");
    assert_eq!(
        fs::read_to_string(s.record().join("pre-image")).expect("pre-image"),
        BODY,
        "the first run's pre-image must not be overwritten"
    );
}

// Left out on Windows, per `design@knowledge-architect@platform-skips`: the liveness of a
// process there is `issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`.
#[test]
#[cfg_attr(
    windows,
    ignore = "the liveness of a run is read wrongly on Windows, which is development workflow"
)]
fn restore_refuses_while_the_owning_run_is_alive() {
    // The first run leaves its record, and a child of this test stands for its owner. A restore would
    // put the original back under a live run, whose command would then measure unmutated code.
    let s = Sandbox::new("alive");
    s.write(FILE, BODY);
    s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'x\\n' >> src/f.rs",
    ]);
    let live = Live::start();
    fs::write(s.record().join("owner-pid"), live.pid().to_string()).expect("writing a live owner");

    let (ok, out) = s.run(&["restore"]);
    assert!(!ok, "{out}");
    assert!(out.contains("still going"), "{out}");
    let (ok, out) = s.run(&["restore", "--discard"]);
    assert!(!ok, "discard must be guarded too: {out}");
    assert!(s.record().join("pre-image").is_file());
}

#[test]
fn restore_discard_drops_the_record_without_writing() {
    let s = Sandbox::new("discard");
    s.write(FILE, BODY);
    s.run(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'x\\n' >> src/f.rs",
    ]);
    let before = s.read(FILE);

    let (ok, out) = s.run(&["restore", "--discard"]);
    assert!(ok, "{out}");
    assert!(out.contains("no file was written"), "{out}");
    assert_eq!(s.read(FILE), before, "discard writes nothing");
    assert!(!s.record().exists());
}

#[test]
fn restore_with_no_record_says_so_and_succeeds() {
    let s = Sandbox::new("norecord");
    let (ok, out) = s.run(&["restore"]);
    assert!(ok, "{out}");
    assert!(out.contains("nothing to restore"), "{out}");
}

#[test]
fn an_incomplete_record_is_reported_rather_than_restored() {
    let s = Sandbox::new("incomplete");
    fs::create_dir_all(s.record()).expect("claiming by hand");
    let (ok, out) = s.run(&["restore"]);
    assert!(!ok, "{out}");
    assert!(out.contains("incomplete"), "{out}");

    let (ok, out) = s.run(&["restore", "--discard"]);
    assert!(
        ok,
        "discard clears a claim that never became a record: {out}"
    );
    assert!(!Path::new(&s.record()).exists());
}

/// Code 1 says that the file may need a look, so a bad argument must not give it.
#[test]
fn an_argument_the_declaration_does_not_admit_exits_two() {
    let s = Sandbox::new("usage");
    let invalid: [&[&str]; 7] = [
        // An unknown flag, on each subcommand.
        &["run", "--nonsense", "x", "--", "true"],
        &["restore", "--bogus"],
        // No subcommand at all.
        &[],
        // Neither mutation form, both forms, and half of one.
        &["run", "--file", FILE, "--", "true"],
        &[
            "run",
            "--file",
            FILE,
            "--replace",
            "a",
            "--patch",
            "p.diff",
            "--",
            "true",
        ],
        &["run", "--file", FILE, "--replace", "a", "--", "true"],
        // The value of `--file` is forgotten. The next flag must not be taken for a file name.
        &[
            "run",
            "--file",
            "--replace",
            "X",
            "--with",
            "Y",
            "--",
            "true",
        ],
    ];
    for args in invalid {
        let (ok, out, code) = s.run_coded(args);
        assert!(!ok, "{args:?} must be refused: {out}");
        assert_eq!(
            code, 2,
            "{args:?} is a could-not-run, not a tree report: {out}"
        );
    }
    // Nor can a run start without a command to measure.
    let (_, _, code) = s.run_coded(&["run", "--file", FILE, "--replace", "a", "--with", "b"]);
    assert_eq!(code, 2);
}

// ---- the child process ----

/// The variable that tells this test executable it was started as a mode's child, and carries the
/// arguments, separated by the unit separator.
const CHILD_ARGS: &str = "KNOWLEDGE_ARCHITECT_MUTATE_TEST_CHILD";

#[derive(clap::Parser)]
struct Cli {
    #[command(subcommand)]
    command: knowledge_architect_mutate::MutateCommand,
}

/// A command that runs one mode as a child process, in `root`, with `args` as a maintenance
/// binary's `mutate` command would receive them.
fn child(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(std::env::current_exe().expect("the test executable"));
    c.args(["--exact", "child_entry", "--nocapture", "--test-threads=1"])
        .env(CHILD_ARGS, args.join("\u{1f}"))
        .current_dir(root);
    c
}

/// Does nothing unless [`child`] started it. Then it parses the arguments as a maintenance binary does,
/// clap exiting 2 on a refusal, runs the mode over the working directory and exits with its code.
#[test]
fn child_entry() {
    let Ok(joined) = std::env::var(CHILD_ARGS) else {
        return;
    };
    use clap::Parser;
    let args = std::iter::once("mutate").chain(joined.split('\u{1f}').filter(|a| !a.is_empty()));
    let cli = Cli::try_parse_from(args).unwrap_or_else(|e| e.exit());
    let root = std::env::current_dir().expect("a working directory");
    let code = knowledge_architect_mutate::run(&root, &cli.command);
    let code = [0u8, 1, 2]
        .into_iter()
        .find(|n| code == std::process::ExitCode::from(*n))
        .expect("the modes exit 0, 1 or 2");
    std::process::exit(i32::from(code));
}

// The sandbox commits nothing, so every byte of the file is uncommitted work.
#[test]
fn a_run_killed_mid_mutation_is_restored_byte_for_byte() {
    let s = Sandbox::new("killed");
    let body = "uncommitted edit\nline2\nSITE\nline4\nno newline at the end";
    s.write(FILE, body);
    let mut run = child(
        s.root(),
        &[
            "run",
            "--file",
            FILE,
            "--replace",
            "SITE",
            "--with",
            "MUT",
            "--no-baseline",
            "--",
            "sh",
            "-c",
            // It outlives the run, so it stops on the target too: the test can end, and its
            // directory go, before the loop next looks for `stop`.
            "while [ -e src/f.rs ] && [ ! -e stop ]; do sleep 0.05; done",
        ],
    )
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .spawn()
    .expect("starting the run");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !s.read(FILE).contains("MUT") {
        assert!(
            std::time::Instant::now() < deadline,
            "the run never applied its mutation"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    run.kill().expect("killing the run");
    run.wait().expect("reaping the run");
    // The command the run started outlives it, per `design@mutate@what-can-leave-a-mutant-or-a-command-behind`;
    // stop it.
    s.write("stop", "");
    assert!(
        s.read(FILE).contains("MUT"),
        "the kill left the mutant on disk"
    );

    let (ok, out, code) = s.run_coded(&["restore"]);
    assert!(ok, "{out}");
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.read(FILE), body, "the file must come back byte for byte");
    assert!(!s.record().exists(), "{out}");
}

// A claim left by a refusal would block the next run.
#[test]
fn a_pattern_that_does_not_occur_once_exits_two_and_claims_nothing() {
    let s = Sandbox::new("refused");
    s.write(FILE, "x\nx\n");
    for (pattern, says) in [
        ("x", "occurs 2 times"),
        ("x", "on lines 1, 2"),
        ("absent", "does not occur"),
    ] {
        let (_, out, code) = s.run_coded(&[
            "run",
            "--file",
            FILE,
            "--replace",
            pattern,
            "--with",
            "y",
            "--",
            "true",
        ]);
        assert_eq!(code, 2, "{out}");
        assert!(out.contains(says), "{out}");
        assert_eq!(s.read(FILE), "x\nx\n");
        assert!(!s.record().exists(), "{out}");
    }
}

/// Replacing another place than the one meant would answer a question nobody asked.
#[test]
fn a_line_chooses_among_equal_texts_and_a_wrong_one_is_refused() {
    let s = Sandbox::new("line");
    let body = "SITE\nother\n  SITE; SITE;\nSITE\n";
    s.write(FILE, body);
    let on_line = |line: &str| {
        let copy = ["--no-baseline", "--line", line, "--", "cp", FILE, "seen"];
        s.run_coded(&args(&copy))
    };
    let (_, out, code) = on_line("4");
    assert_eq!(code, 0, "{out}");
    assert_eq!(s.read("seen"), "SITE\nother\n  SITE; SITE;\nMUT\n");

    for (line, says) in [
        (
            "2",
            "does not start on line 2. Lines where it starts: 1, 3, 3, 4.",
        ),
        ("3", "starts 2 times on line 3."),
    ] {
        let (_, out, code) = on_line(line);
        assert_eq!(code, 2, "{out}");
        assert!(out.contains(says), "{out}");
    }
    assert_eq!(s.read(FILE), body);

    // The refusal without the option says how to go on.
    let (_, out, _) = s.run_coded(&args(&["--", "true"]));
    assert!(out.contains("Name one of them with --line"), "{out}");
}

#[test]
fn a_red_baseline_exits_two_before_the_target_is_written() {
    let s = Sandbox::new("red");
    s.write(FILE, BODY);
    // The command records what it saw, so a mutation applied before it ran would show.
    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--",
        "sh",
        "-c",
        "cat src/f.rs >> seen; false",
    ]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("already fails over the unmutated tree"),
        "{out}"
    );
    assert!(!s.record().exists());
    assert_eq!(
        s.read("seen"),
        BODY,
        "the baseline ran once, over the unmutated file"
    );
    assert_eq!(s.read(FILE), BODY);
}

#[test]
fn restore_refuses_a_changed_file_and_prints_the_reverse_patch() {
    let s = Sandbox::new("changed");
    s.write(FILE, BODY);
    // A run whose command edits the file leaves its record, as a killed run would.
    let (_, _, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'edited\\n' >> src/f.rs",
    ]);
    assert_eq!(code, 1);
    let changed = s.read(FILE);

    let (_, out, code) = s.run_coded(&["restore"]);
    assert_eq!(code, 1, "{out}");
    assert_eq!(s.read(FILE), changed, "restore wrote nothing");
    assert!(
        out.contains("git -c core.autocrlf=false apply -R -p1 "),
        "{out}"
    );
    assert!(out.contains("apply -R -p1 -C1"), "{out}");
    assert!(s.record().join("pre-image").is_file());
}

#[test]
fn the_mutation_is_shown_present_before_the_command_runs() {
    let s = Sandbox::new("shown");
    s.write(FILE, BODY);
    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "echo COMMAND-RAN",
    ]);
    assert_eq!(code, 0, "{out}");
    let shown = out
        .find("mutation applied to src/f.rs, first changed line 3")
        .expect("the read-back line");
    let ran = out.find("COMMAND-RAN").expect("the command's output");
    assert!(shown < ran, "{out}");
}

#[test]
fn outside_a_repository_the_run_exits_two() {
    let s = Sandbox::new("nogit");
    fs::remove_dir_all(s.root().join(".git")).expect("removing the repository");
    s.write(FILE, BODY);
    // GIT_CEILING_DIRECTORIES keeps git from finding a repository above the temporary directory.
    let out = child(
        s.root(),
        &[
            "run",
            "--file",
            FILE,
            "--replace",
            "SITE",
            "--with",
            "MUT",
            "--",
            "true",
        ],
    )
    .env(
        "GIT_CEILING_DIRECTORIES",
        s.root().parent().expect("a parent"),
    )
    .output()
    .expect("running the child");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(s.read(FILE), BODY);
}

#[test]
fn a_patch_mutation_runs_and_restores() {
    let s = Sandbox::new("patch");
    s.write(FILE, BODY);
    s.write("m.diff", DELETE_SITE);
    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--patch",
        "m.diff",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "! grep -q SITE src/f.rs",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("mutation applied to src/f.rs"), "{out}");
    assert!(
        out.contains("SURVIVED"),
        "the command saw the line deleted: {out}"
    );
    assert_eq!(s.read(FILE), BODY);
}

/// A patch that deletes the line `SITE` of [`BODY`].
const DELETE_SITE: &str =
    "--- a/src/f.rs\n+++ b/src/f.rs\n@@ -1,5 +1,4 @@\n line1\n line2\n-SITE\n line4\n line5\n";

/// The arguments of a `--patch` run over a command that passes.
const RUN_PATCH: [&str; 7] = ["run", "--file", FILE, "--patch", "m.diff", "--", "true"];

// What a killed run leaves has to be in the claim, where `--discard` removes it. This temporary
// directory does not exist, so a run that used it would fail or make it.
#[test]
fn a_patch_run_makes_nothing_in_the_temporary_directory() {
    let s = Sandbox::new("patch-tmpdir");
    s.write(FILE, BODY);
    s.write("m.diff", DELETE_SITE);
    let absent = s.root().join("absent");
    let out = child(s.root(), &RUN_PATCH)
        // Windows reads the two others.
        .env("TMPDIR", &absent)
        .env("TMP", &absent)
        .env("TEMP", &absent)
        .output()
        .expect("running the child");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!absent.exists(), "the run made its temporary directory");
    assert!(!s.record().exists());
    assert_eq!(s.read(FILE), BODY);
}

/// A linked worktree of the sandbox, at `linked`, holding a commit of what the sandbox holds.
fn linked_worktree(s: &Sandbox) -> PathBuf {
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "base",
        ],
        &["worktree", "add", "-q", "linked"],
    ] {
        let git = Command::new("git")
            // The file is compared byte for byte, and the machine's setting could convert it at the
            // checkout, per `design@mutate@patches-applied-without-git-conversions`.
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(s.root())
            .status()
            .expect("running git");
        assert!(git.success(), "git {args:?}");
    }
    let linked = s.root().join("linked");
    assert!(linked.join(".git").is_file());
    linked
}

// There `.git` is a file, and the git directory is elsewhere.
#[test]
fn a_patch_run_works_in_a_linked_worktree() {
    let s = Sandbox::new("patch-worktree");
    s.write(FILE, BODY);
    let linked = linked_worktree(&s);
    s.write("linked/m.diff", DELETE_SITE);
    let out = child(&linked, &RUN_PATCH)
        .output()
        .expect("running the child");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("SURVIVED"), "{text}");
    assert_eq!(s.read("linked/src/f.rs"), BODY);
    let record = knowledge_architect_mutate::record_dir(&linked).expect("a repository");
    // Git resolves the links and the short names of the path it answers. The record does not exist, so
    // its parent, which does, is what is compared.
    let canonical = |path: &Path| path.canonicalize().expect("the directory exists");
    assert!(canonical(record.parent().expect("a parent"))
        .starts_with(canonical(&s.root().join(".git/worktrees"))));
    assert!(!record.exists());
}

/// The hash that git gives the bytes of `file`, with nothing converted.
fn blob(root: &Path, file: &str) -> String {
    let out = Command::new("git")
        .args(["hash-object", "--no-filters", "--", file])
        .current_dir(root)
        .output()
        .expect("running git");
    assert!(out.status.success(), "git hash-object");
    String::from_utf8(out.stdout).expect("a hash").trim().into()
}

// In most cases a setting of the machine's git, or the target itself where it is a `.gitattributes`,
// would convert the content or the patch. The mutant still has to be the one the patch names, byte for
// byte. A patch that changes nothing, or whose context differs, has to be refused.
#[test]
fn a_patch_run_converts_nothing_that_the_machine_s_git_is_set_to_convert() {
    let crlf = BODY.replace('\n', "\r\n");
    let attributes = "* text eol=crlf\n*.x -text\n";
    let empty = "diff --git a/src/f.rs b/src/f.rs\nold mode 100644\nnew mode 100755\n";
    let spaces = DELETE_SITE
        .replace("-SITE\n", "-SITE\n+MUT  \n")
        .replace("+1,4", "+1,5");
    let to_crlf: &[(&str, &str)] = &[
        ("core.attributesFile", "{root}/machine-attributes"),
        ("core.eol", "crlf"),
    ];
    let autocrlf: &[(&str, &str)] = &[("core.autocrlf", "true")];
    let fix: &[(&str, &str)] = &[("apply.whitespace", "fix")];
    let ident: &[(&str, &str)] = &[("core.attributesFile", "{root}/ident-attributes")];
    let filter: &[(&str, &str)] = &[
        ("core.attributesFile", "{root}/filter-attributes"),
        ("filter.upper.smudge", "tr a-z A-Z"),
    ];
    let encoding: &[(&str, &str)] = &[("core.attributesFile", "{root}/encoding-attributes")];
    let spaced: &[(&str, &str)] = &[("apply.ignoreWhitespace", "change")];
    let keyword = format!("{BODY}$Id$\n");
    let wide = BODY.replace("line2", "line 2");
    // Each: the target, its content, the patch, the configuration, and the mutant, or none where the
    // patch is refused.
    for (file, body, patch, config, mutant) in [
        (FILE, BODY, DELETE_SITE, autocrlf, Some(BODY.replace("SITE\n", ""))),
        (FILE, BODY, DELETE_SITE, to_crlf, Some(BODY.replace("SITE\n", ""))),
        (
            FILE,
            &crlf,
            &crlf_hunk(DELETE_SITE),
            autocrlf,
            Some(crlf.replace("SITE\r\n", "")),
        ),
        (FILE, &crlf, DELETE_SITE, &[][..], None),
        (FILE, BODY, &spaces, fix, Some(BODY.replace("SITE\n", "MUT  \n"))),
        (
            ".gitattributes",
            attributes,
            "--- a/.gitattributes\n+++ b/.gitattributes\n@@ -1,2 +1,2 @@\n * text eol=crlf\n-*.x -text\n+*.y -text\n",
            &[][..],
            Some(attributes.replace("*.x", "*.y")),
        ),
        (FILE, BODY, empty, autocrlf, None),
        (FILE, BODY, empty, to_crlf, None),
        (FILE, &keyword, DELETE_SITE, ident, Some(keyword.replace("SITE\n", ""))),
        (FILE, BODY, DELETE_SITE, filter, Some(BODY.replace("SITE\n", ""))),
        (FILE, BODY, DELETE_SITE, encoding, Some(BODY.replace("SITE\n", ""))),
        (FILE, &wide, &DELETE_SITE.replace("line2", "line  2"), spaced, None),
    ] {
        let s = Sandbox::new("patch-conversion");
        s.write(file, body);
        s.write("m.diff", patch);
        s.write("machine-attributes", "* text=auto\n");
        s.write("ident-attributes", "* ident\n");
        s.write("filter-attributes", "* filter=upper\n");
        s.write("encoding-attributes", "* working-tree-encoding=UTF-16\n");
        s.write("expected", mutant.as_deref().unwrap_or_default());
        let mut run = child(
            s.root(),
            &[
                "run",
                "--file",
                file,
                "--patch",
                "m.diff",
                "--no-baseline",
                "--",
                "git",
                "hash-object",
                "--no-filters",
                "--",
                file,
            ],
        );
        let root = s.root().to_string_lossy().replace('\\', "/");
        // Nothing of the machine's own git enters, so each case is the configuration it names.
        run.env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", s.root().join("no-such-file"))
            .env("GIT_CONFIG_COUNT", config.len().to_string());
        for (i, (key, value)) in config.iter().enumerate() {
            run.env(format!("GIT_CONFIG_KEY_{i}"), key)
                .env(format!("GIT_CONFIG_VALUE_{i}"), value.replace("{root}", &root));
        }
        let out = run.output().expect("running the child");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let case = format!("{file:?} {body:?} {patch:?} {config:?}: {text}");
        match mutant {
            Some(_) => {
                assert_eq!(out.status.code(), Some(0), "{case}");
                assert!(text.contains(&blob(s.root(), "expected")), "{case}");
            }
            None => assert_eq!(out.status.code(), Some(2), "{case}"),
        }
        assert_eq!(s.read(file), body, "{case}");
    }
}

/// `patch` with CRLF at the end of each line of a hunk's content, as a patch over a CRLF file is.
fn crlf_hunk(patch: &str) -> String {
    patch
        .split_inclusive('\n')
        .map(|line| match line.strip_suffix('\n') {
            Some(bare)
                if line.starts_with([' ', '-', '+'])
                    && !line.starts_with("---")
                    && !line.starts_with("+++") =>
            {
                format!("{bare}\r\n")
            }
            _ => line.to_string(),
        })
        .collect()
}

// Git sets both for an alias that is run through `--git-dir` and `--work-tree`.
#[test]
fn a_patch_run_ignores_a_work_tree_the_environment_names() {
    let s = Sandbox::new("patch-work-tree");
    s.write(FILE, BODY);
    s.write("m.diff", DELETE_SITE);
    let out = child(s.root(), &RUN_PATCH)
        .env("GIT_DIR", s.root().join(".git"))
        .env("GIT_WORK_TREE", s.root())
        .output()
        .expect("running the child");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("SURVIVED"), "{text}");
    assert_eq!(s.read(FILE), BODY);
}

// Git exports `GIT_DIR` to an alias in a linked worktree. A `git init` that receives it marks the main
// repository as bare.
#[test]
fn a_patch_run_started_by_git_leaves_the_main_repository_as_it_was() {
    let s = Sandbox::new("patch-by-git");
    s.write(FILE, BODY);
    let linked = linked_worktree(&s);
    s.write("linked/m.diff", DELETE_SITE);
    let config = s.read(".git/config");
    let run = child(&linked, &RUN_PATCH);
    let mut git = Command::new("git");
    git.args([
        "-c",
        "alias.mm=!\"$RUN\" --exact child_entry --nocapture",
        "mm",
    ])
    .env("RUN", run.get_program())
    .current_dir(&linked);
    for (name, value) in run.get_envs() {
        git.env(name, value.expect("a value"));
    }
    let out = git.output().expect("running git");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("SURVIVED"), "{text}");
    assert_eq!(s.read(".git/config"), config);
    assert_eq!(s.read("linked/src/f.rs"), BODY);
}

/// A patch that gives the line `SITE` of [`BODY`] two trailing spaces, which `apply.whitespace=fix`
/// takes away, and the arguments of a run of it whose command passes only over the two spaces.
const ADD_SPACES: &str = "--- a/src/f.rs\n+++ b/src/f.rs\n@@ -1,5 +1,5 @@\n line1\n line2\n-SITE\n+SITE  \n line4\n line5\n";
const RUN_ADD_SPACES: [&str; 11] = [
    "run",
    "--file",
    FILE,
    "--patch",
    "m.diff",
    "--no-baseline",
    "--",
    "grep",
    "-q",
    "SITE  $",
    FILE,
];

// A patch is applied in a repository of its own, which the project's configuration does not reach.
#[test]
fn the_project_s_git_configuration_does_not_rewrite_the_mutant() {
    let s = Sandbox::new("patch-config");
    s.write(FILE, BODY);
    s.write("m.diff", ADD_SPACES);
    let config = format!("{}[apply]\n\twhitespace = fix\n", s.read(".git/config"));
    s.write(".git/config", &config);
    let (_, out, code) = s.run_coded(&RUN_ADD_SPACES);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("SURVIVED"), "{out}");
    assert_eq!(s.read(FILE), BODY);
}

// The first names a repository whose configuration would rewrite the mutant. The second would receive
// the objects that git writes.
#[test]
fn a_patch_run_ignores_the_common_and_object_directories_the_environment_names() {
    let s = Sandbox::new("patch-common-dir");
    s.write(FILE, BODY);
    s.write("m.diff", ADD_SPACES);
    s.write("other.git/config", "[apply]\n\twhitespace = fix\n");
    fs::create_dir_all(s.root().join("other.git/refs")).expect("made");
    let objects = s.root().join("objects");
    fs::create_dir(&objects).expect("made");

    let out = child(s.root(), &RUN_ADD_SPACES)
        .env("GIT_COMMON_DIR", s.root().join("other.git"))
        .env("GIT_OBJECT_DIRECTORY", &objects)
        .output()
        .expect("running the child");
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("SURVIVED"), "{text}");
    assert_eq!(fs::read_dir(&objects).expect("readable").count(), 0);
    assert_eq!(s.read(FILE), BODY);
}

// The target has the name of a file of the record, so a scratch that put it into the claim directly
// would mix it with the record's files. The `git` here kills the run that asks it to apply. It is a
// shell script, which Windows does not find as `git`, per
// `issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`, so the test is left out there, per
// `design@knowledge-architect@platform-skips`.
#[test]
#[cfg_attr(
    windows,
    ignore = "a shell script stands for git, which Windows does not run, and the hand mutation is development workflow"
)]
fn a_run_killed_while_planning_its_patch_leaves_its_scratch_in_the_claim_alone() {
    let s = Sandbox::new("patch-killed");
    s.write("manifest", BODY);
    s.write("m.diff", &DELETE_SITE.replace("src/f.rs", "manifest"));
    s.write("tmp/kept", "");
    // Written by another process. A program that this one has open for writing while another test
    // starts a child cannot be run.
    let stub = "mkdir bin && cat > bin/git && chmod +x bin/git";
    let mut write = Command::new("sh")
        .args(["-c", stub])
        .current_dir(s.root())
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("running sh");
    use std::io::Write;
    write
        .stdin
        .take()
        .expect("its stdin")
        .write_all(
            b"#!/bin/sh\nfor a; do if [ \"$a\" = apply ]; then kill -9 $PPID; exit 1; fi; done\n\
              PATH=${PATH#*:} exec git \"$@\"\n",
        )
        .expect("the program is written");
    assert!(write.wait().expect("sh").success());
    let path = std::env::var("PATH").expect("PATH is set");
    let out = child(
        s.root(),
        &[
            "run", "--file", "manifest", "--patch", "m.diff", "--", "true",
        ],
    )
    .env("PATH", format!("{}:{path}", s.root().join("bin").display()))
    .env("TMPDIR", s.root().join("tmp"))
    .output()
    .expect("running the child");
    assert_eq!(out.status.code(), None, "the run is killed: {out:?}");
    assert_eq!(
        fs::read_dir(s.root().join("tmp"))
            .expect("readable")
            .count(),
        1,
        "only the file the test wrote"
    );

    let scratch = fs::read_dir(s.record())
        .expect("the claim stands")
        .filter(|e| {
            e.as_ref()
                .expect("an entry")
                .path()
                .join("tree/manifest")
                .is_file()
        })
        .count();
    assert_eq!(scratch, 1, "the scratch is in the claim");
    let (_, out, code) = s.run_coded(&["restore"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("incomplete"), "{out}");
    let (_, out, code) = s.run_coded(&["restore", "--discard"]);
    assert_eq!(code, 0, "{out}");
    assert!(!s.record().exists(), "{out}");
    assert_eq!(s.read("manifest"), BODY);
}

// The first has mutated the file and must restore it. The second is a bad argument and starts nothing.
#[test]
fn a_probe_that_cannot_run_gives_no_verdict_and_an_empty_one_never_starts() {
    let s = Sandbox::new("probe-odd");
    s.write(FILE, BODY);
    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--no-baseline",
        "--build",
        "no-such-program-for-a-probe",
        "--",
        "true",
    ]);
    assert_eq!(code, 1, "{out}");
    assert!(!out.contains("unmutatable"), "{out}");
    assert!(!out.contains("SURVIVED"), "{out}");
    assert_eq!(s.read(FILE), BODY);

    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--replace",
        "SITE",
        "--with",
        "MUT",
        "--build",
        " ",
        "--",
        "true",
    ]);
    assert_eq!(code, 2, "{out}");
    assert!(!out.contains("mutation applied"), "{out}");
    assert!(!s.record().exists(), "{out}");
}

const RUN_MUT: [&str; 7] = ["run", "--file", FILE, "--replace", "SITE", "--with", "MUT"];

fn args<'a>(rest: &[&'a str]) -> Vec<&'a str> {
    RUN_MUT
        .iter()
        .copied()
        .chain(rest.iter().copied())
        .collect()
}

// As by an editor or a formatter. The mutant was planned from the content before that edit.
#[test]
fn an_edit_saved_during_the_baseline_is_kept() {
    let s = Sandbox::new("baseline-edit");
    s.write(FILE, BODY);
    let script = "if [ ! -e done ]; then printf 'saved\\n' >> src/f.rs; touch done; fi";
    let (_, out, code) = s.run_coded(&args(&["--", "sh", "-c", script]));
    assert_eq!(code, 2, "{out}");
    assert_eq!(s.read(FILE), format!("{BODY}saved\n"), "{out}");
    assert!(!s.record().exists(), "{out}");
}

/// The line that holds the verdict.
fn verdict(out: &str) -> &str {
    out.lines()
        .find(|line| line.starts_with("src/f.rs: "))
        .unwrap_or_else(|| panic!("no verdict: {out}"))
}

/// A lock file that a build rewrote stays rewritten, and its owner would find the change later without
/// knowing where it came from.
#[test]
fn a_verdict_names_the_other_tracked_files_that_changed() {
    let s = Sandbox::new("others");
    s.write(FILE, BODY);
    for name in ["committed", "edited", "untouched", "reverted", "deleted"] {
        s.write(name, "committed\n");
    }
    let git = |args: &[&str]| {
        let done = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(s.root())
            .status();
        assert!(done.expect("git runs").success(), "{args:?}");
    };
    git(&["add", "."]);
    git(&["commit", "-q", "--no-verify", "-m", "c"]);
    // Uncommitted work from before the run is no news. The mutated file has some too.
    s.write(FILE, &format!("{BODY}mine\n"));
    for name in ["edited", "untouched", "reverted"] {
        s.write(name, "mine\n");
    }

    let (ok, out) = s.run(&args(&["--", "touch", "committed", "new"]));
    assert!(ok, "{out}");
    assert!(!verdict(&out).contains("changed"), "{out}");

    let changes = |script: &str| {
        let (ok, out) = s.run(&args(&["--no-baseline", "--", "sh", "-c", script]));
        assert!(ok, "{out}");
        let (_, names) = verdict(&out)
            .split_once(". Also changed during the run, and not put back: ")
            .unwrap_or_else(|| panic!("{out}"));
        names.to_string()
    };
    assert_eq!(changes("echo lock > committed"), "committed");
    // Git lists the first both before and after the run, and `reverted` only before.
    assert_eq!(changes("echo again > edited"), "edited");
    assert_eq!(
        changes("echo committed > reverted; rm deleted"),
        "deleted, reverted"
    );
    assert_eq!(s.read("committed"), "lock\n", "nothing else is put back");

    let all = "for f in committed edited reverted untouched; do echo all > $f; done";
    assert_eq!(changes(all), "committed, edited, reverted and 1 more");
}

/// A workspace can keep its lock file above the project.
#[test]
fn a_changed_file_above_the_project_is_named_too() {
    let s = Sandbox::new("others-above");
    s.write("sub/src/f.rs", BODY);
    s.write("lock", "a\n");
    s.write("sub/own", "a\n");
    let added = Command::new("git")
        .args(["add", "."])
        .current_dir(s.root())
        .status();
    assert!(added.expect("git runs").success());
    let script = "echo b > ../lock; echo b > own";
    let run = args(&["--no-baseline", "--", "sh", "-c", script]);
    let out = child(&s.root().join("sub"), &run).output().expect("a run");
    let out = String::from_utf8_lossy(&out.stdout);
    let above = s.root().canonicalize().expect("the root").join("lock");
    let above = above.display().to_string().replace('\\', "/");
    let end = format!("not put back: {above}, own");
    assert!(verdict(&out).replace('\\', "/").ends_with(&end), "{out}");
}

// Each is refused before the baseline, which can take minutes.
#[test]
fn a_patch_naming_another_file_not_applying_or_changing_nothing_is_refused() {
    let s = Sandbox::new("patch-odd");
    s.write(FILE, BODY);
    s.write(
        "other.diff",
        "--- a/src/f.rs\n+++ b/src/f.rs\n@@ -1,5 +1,4 @@\n line1\n line2\n-SITE\n line4\n line5\n\
         --- /dev/null\n+++ b/src/g.rs\n@@ -0,0 +1 @@\n+new\n",
    );
    s.write(
        "empty.diff",
        "diff --git a/src/f.rs b/src/f.rs\nold mode 100644\nnew mode 100755\n",
    );
    s.write("moved.diff", &DELETE_SITE.replace("line2", "line9"));
    for (patch, says) in [
        ("other.diff", "the patch names src/g.rs"),
        ("moved.diff", "the patch does not apply to src/f.rs"),
        ("empty.diff", "the patch does not change src/f.rs"),
    ] {
        let (_, out, code) = s.run_coded(&[
            "run",
            "--file",
            FILE,
            "--patch",
            patch,
            "--",
            "sh",
            "-c",
            "touch ran",
        ]);
        assert_eq!(code, 2, "{patch}: {out}");
        assert!(out.contains(says), "{patch}: {out}");
        assert!(!s.record().exists(), "{patch}: {out}");
        assert!(
            !s.root().join("ran").exists(),
            "{patch}: the baseline ran: {out}"
        );
        assert!(!s.root().join("src/g.rs").exists(), "{patch}: {out}");
        assert_eq!(s.read(FILE), BODY);
    }
}

#[test]
fn a_target_through_a_symlink_in_git_or_not_a_file_is_refused() {
    let s = Sandbox::new("odd-targets");
    s.write("real/f.rs", BODY);
    link_dir(s.root().join("real"), s.root().join("link"));
    fs::create_dir(s.root().join("dir")).expect("a directory");
    let mut cases = vec![
        ("link/f.rs", "symlink"),
        (".git/HEAD", "git directory"),
        ("dir", "not a regular file"),
    ];
    // Windows has no named pipe in a directory, per `design@knowledge-architect@platform-skips`.
    if cfg!(unix) {
        // Without the refusal, the run would wait on this pipe and the test would hang.
        let fifo = Command::new("mkfifo")
            .arg(s.root().join("pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success());
        cases.push(("pipe", "not a regular file"));
    }
    for (file, says) in cases {
        let (_, out, code) = s.run_coded(&[
            "run",
            "--file",
            file,
            "--replace",
            "SITE",
            "--with",
            "MUT",
            "--",
            "true",
        ]);
        assert_eq!(code, 2, "{file}: {out}");
        assert!(out.contains(says), "{file}: {out}");
    }
    assert_eq!(s.read("real/f.rs"), BODY);
}

// The `ln -s` of Git for Windows copies the file instead, per
// `issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`, so the test is left out there, per
// `design@knowledge-architect@platform-skips`.
#[test]
#[cfg_attr(
    windows,
    ignore = "`ln -s` makes a copy under Git for Windows, and the hand mutation is development workflow"
)]
fn the_restore_writes_through_no_symlink_the_command_left() {
    let s = Sandbox::new("symlink-left");
    s.write(FILE, BODY);
    // The link points at a copy of the mutant, so the comparison alone would read it as safe.
    let to_copy = "cp src/f.rs copy.rs && rm src/f.rs && ln -s ../copy.rs src/f.rs";
    let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--", "sh", "-c", to_copy]));
    assert_eq!(code, 1, "{out}");
    assert!(
        s.read("copy.rs").contains("MUT"),
        "nothing was written through the link"
    );
    assert!(s.record().join("pre-image").is_file());

    let t = Sandbox::new("dangling-left");
    t.write(FILE, BODY);
    let dangling = "rm src/f.rs && ln -s ../far.rs src/f.rs";
    let (_, out, code) = t.run_coded(&args(&["--no-baseline", "--", "sh", "-c", dangling]));
    assert_eq!(code, 1, "{out}");
    assert!(
        !t.root().join("far.rs").exists(),
        "nothing was written through the link"
    );
    assert!(t.record().join("pre-image").is_file());
}

#[test]
fn a_probe_makes_a_failure_a_catch_and_an_unspawnable_command_no_verdict() {
    let s = Sandbox::new("verdicts");
    s.write(FILE, BODY);
    let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--build", "true", "--", "false"]));
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("src/f.rs: caught, "), "{out}");
    assert!(!out.contains("--build"), "{out}");

    let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--", "no-such-program-to-run"]));
    assert_eq!(code, 1, "{out}");
    assert!(
        !out.contains("caught") && !out.contains("SURVIVED"),
        "{out}"
    );
    assert_eq!(s.read(FILE), BODY);
}

// A record left by a refusal would block every later run.
#[test]
fn a_refusal_before_the_write_leaves_no_record() {
    let s = Sandbox::new("refusals");
    s.write(FILE, BODY);
    let (_, out, code) = s.run_coded(&args(&["--", "no-such-program-to-run"]));
    assert_eq!(code, 2, "{out}");
    assert!(!s.record().exists(), "unspawnable baseline: {out}");

    // Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`. Root reads and
    // writes a file whatever its mode, as in a container, so nothing is refused there.
    #[cfg(unix)]
    for mode in [0o000, 0o444] {
        use std::os::unix::fs::PermissionsExt;
        let probe = s.write("probe", "");
        fs::set_permissions(&probe, fs::Permissions::from_mode(mode)).expect("chmod");
        let opened = fs::OpenOptions::new().read(true).write(true).open(&probe);
        fs::set_permissions(&probe, fs::Permissions::from_mode(0o644)).expect("chmod");
        if opened.is_ok() {
            continue;
        }
        fs::set_permissions(s.root().join(FILE), fs::Permissions::from_mode(mode)).expect("chmod");
        let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--", "true"]));
        fs::set_permissions(s.root().join(FILE), fs::Permissions::from_mode(0o644)).expect("chmod");
        assert_eq!(code, 2, "mode {mode:o}: {out}");
        assert!(!s.record().exists(), "mode {mode:o}: {out}");
        assert_eq!(s.read(FILE), BODY);
    }
}

// A run killed between writing the record and writing the file leaves this.
#[test]
fn a_record_over_an_unmutated_file_is_cleared_by_restore() {
    let s = Sandbox::new("already");
    s.write(FILE, BODY);
    knowledge_architect_mutate::Record::at(s.record())
        .claim()
        .expect("claiming");
    knowledge_architect_mutate::Record::at(s.record())
        .write(FILE, BODY, "mutant\n", None)
        .expect("writing the record");
    // A process of the test's own that has ended, whose pid names no live run.
    let mut ended = Command::new("git")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("running git");
    assert!(ended.wait().expect("git").success());
    fs::write(s.record().join("owner-pid"), ended.id().to_string()).expect("no live owner");
    let (_, out, code) = s.run_coded(&["restore"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("already held its pre-image"), "{out}");
    assert!(!s.record().exists(), "{out}");
}

// A restore that refuses prints the reverse of the caller's own patch, so the record has to hold it.
// The list of files shows that nothing of the planning stays. Name a new one in the documentation of
// `Record::dir` too.
#[test]
fn a_patch_run_records_its_patch_for_the_reverse() {
    let s = Sandbox::new("patch-record");
    s.write(FILE, BODY);
    s.write("m.diff", DELETE_SITE);
    let (_, out, code) = s.run_coded(&[
        "run",
        "--file",
        FILE,
        "--patch",
        "m.diff",
        "--no-baseline",
        "--",
        "sh",
        "-c",
        "printf 'edited\\n' >> src/f.rs",
    ]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("git -c core.autocrlf=false apply -R -p1 "),
        "{out}"
    );
    let mut held: Vec<String> = fs::read_dir(s.record())
        .expect("the record stands")
        .map(|e| {
            let name = e.expect("an entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect();
    held.sort();
    assert_eq!(
        held,
        [
            "manifest",
            "mutant",
            "mutation.patch",
            "owner-pid",
            "pre-image",
            "root"
        ],
        "{out}"
    );
}

// Something can put the original back while the command runs, as an editor that saves an old buffer
// or a `git checkout`. The command may then have read either text.
#[test]
fn a_file_put_back_during_the_run_gives_no_verdict() {
    let s = Sandbox::new("put-back");
    s.write(FILE, BODY);
    s.write("original", BODY);
    for script in ["cp original src/f.rs", "cp original src/f.rs; false"] {
        let (_, out, code) = s.run_coded(&args(&["--no-baseline", "--", "sh", "-c", script]));
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("src/f.rs: no verdict, "), "{out}");
        assert!(
            !out.contains("SURVIVED") && !out.contains("caught"),
            "{out}"
        );
        assert_eq!(s.read(FILE), BODY);
        assert!(!s.record().exists(), "{out}");
    }
}

// Cargo decides from the time of the file whether to build again. With the old time back, it would
// go on running the mutant.
#[test]
fn a_restored_file_is_newer_than_before_the_run() {
    let s = Sandbox::new("time");
    let path = s.write(FILE, BODY);
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file = fs::File::options().write(true).open(&path).expect("open");
    file.set_modified(old).expect("setting the time");
    drop(file);
    let (ok, out) = s.run(&args(&["--no-baseline", "--", "true"]));
    assert!(ok, "{out}");
    let now = fs::metadata(&path)
        .and_then(|m| m.modified())
        .expect("the time");
    assert!(now > old + std::time::Duration::from_secs(1800), "{now:?}");
}

// As under `| head`, where our own writes fail. A panic there would end the run without a verdict,
// and with the mutant in the file if it came before the restore.
#[test]
fn a_reader_that_goes_away_does_not_stop_the_restore() {
    let s = Sandbox::new("closed");
    s.write(FILE, BODY);
    let script = "touch started; while [ ! -e gone ]; do sleep 0.01; done; \
                  echo b; echo c >&2; grep -q MUT src/f.rs && touch ran";
    let mut run = child(
        s.root(),
        &args(&["--no-baseline", "--", "sh", "-c", script]),
    )
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped())
    .spawn()
    .expect("starting the run");
    // The test harness of the child prints before the run starts, and would panic.
    while !s.root().join("started").exists() {
        assert!(run.try_wait().expect("asking").is_none(), "the run ended");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    drop((run.stdout.take(), run.stderr.take()));
    s.write("gone", "");
    let status = run.wait().expect("the run ends");
    assert_eq!(status.code(), Some(0));
    assert!(s.root().join("ran").exists());
    assert_eq!(s.read(FILE), BODY);
}

// A process left in the background keeps the output open, and the run does not wait for it. The run
// prints to a file here. On Windows the process inherits a pipe that the test would hold, and the
// test itself would wait for it to close.
#[test]
fn a_process_left_in_the_background_does_not_hold_the_run() {
    let s = Sandbox::new("background");
    s.write(FILE, BODY);
    let start = std::time::Instant::now();
    let script = "sleep 20 & echo $! > pid; echo done";
    let printed = fs::File::create(s.root().join("printed")).expect("a file");
    let status = child(
        s.root(),
        &args(&["--no-baseline", "--", "sh", "-c", script]),
    )
    .stderr(printed.try_clone().expect("the same file"))
    .stdout(printed)
    .status()
    .expect("running the child");
    let took = start.elapsed();
    let out = s.read("printed");
    assert!(status.success(), "{out}");
    assert!(out.contains("Last line: done"), "{out}");
    assert!(took.as_secs() < 15, "{took:?}: {out}");
    let _ = Command::new("kill").arg(s.read("pid").trim()).status();
}

// A hook or `git rebase -x` names its own repository in the environment. The record must not go there.
#[test]
fn the_record_stays_with_the_file_whatever_git_dir_says() {
    let s = Sandbox::new("git-dir");
    let other = Sandbox::new("git-dir-other");
    s.write(FILE, BODY);
    let holds = [
        "--no-baseline",
        "--",
        "test",
        "-d",
        ".git/knowledge-architect-mutate",
    ];
    let out = child(s.root(), &args(&holds))
        .env("GIT_DIR", other.root().join(".git"))
        .output()
        .expect("running the child");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("SURVIVED"), "{text}");
}

// A test that makes a repository would otherwise write into the one a hook names.
#[test]
fn the_command_does_not_receive_the_callers_repository() {
    let s = Sandbox::new("env");
    s.write(FILE, BODY);
    let elsewhere = Sandbox::new("env-other");
    let script = "test -z \"$GIT_DIR$GIT_INDEX_FILE\"";
    let out = child(
        s.root(),
        &args(&["--no-baseline", "--", "sh", "-c", script]),
    )
    .env("GIT_DIR", elsewhere.root().join(".git"))
    .env("GIT_INDEX_FILE", elsewhere.root().join(".git/index"))
    .output()
    .expect("running the child");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("SURVIVED"), "{text}");
}

/// Lets a run in `project` be refused its restore by an edit of `file`, runs the first command it
/// prints there, and checks that this took out the mutation and kept the edit.
fn reverses_as_printed(project: &str, file: &str, mutation: &[&str], patch: &str) {
    let case = format!("{project} {file} {mutation:?}");
    let s = Sandbox::new("reverse");
    let body: String = (1..=20).map(|n| format!("line {n}\n")).collect();
    let root = s.root().join(project);
    let target = format!("{project}/{file}");
    s.write(&target, &body);
    s.write(&format!("{project}/m.diff"), patch);
    let edit = format!("sed -i.bak 's/line 15/EDIT/' '{file}'");
    let mut words = vec!["run", "--file", file];
    words.extend(mutation);
    words.extend(["--no-baseline", "--", "sh", "-c", &edit]);
    let out = child(&root, &words).output().expect("running the child");
    let text = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{case}: {text}");
    let printed = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("git "))
        .expect("the command");
    // As Git for Windows is set by default.
    let reversed = Command::new("git")
        .args(printed.split(' ').skip(1))
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "core.autocrlf")
        .env("GIT_CONFIG_VALUE_0", "true")
        .current_dir(&root)
        .status()
        .expect("running git");
    assert!(reversed.success(), "{case}: {printed}");
    assert_eq!(s.read(&target), body.replace("line 15", "EDIT"), "{case}");
}

#[test]
fn the_printed_reverse_works_in_a_project_below_the_top() {
    let patch = ["--patch", "m.diff"];
    let hunk = "@@ -2,3 +2,3 @@\n line 2\n-line 3\n+MUT\n line 4\n";
    // As `git diff --relative` writes it.
    let relative = format!(
        "diff --git a/src/a b.rs b/src/a b.rs\nindex 1111111..2222222 100644\n\
         --- a/src/a b.rs\t\n+++ b/src/a b.rs\t\n{hunk}"
    );
    reverses_as_printed("project", "./src/a b.rs", &patch, &relative);
    // The usual layout of a Python project, where Git guesses the number of directories wrongly.
    let replace = ["--replace", "line 3\n", "--with", "MUT\n"];
    reverses_as_printed("pkg", "pkg/m.py", &replace, "");
    // As `diff -u` names a file at the root.
    let bare = format!("--- m.py\n+++ m.py\n{hunk}");
    reverses_as_printed("pkg", "m.py", &patch, &bare);
}

// As after a full disk. A write empties the file before it fills it.
#[test]
fn restore_repairs_a_file_that_a_failed_write_cut_short() {
    let pre = "one\nSITÉ\nthree\n";
    let mutant = "one\nMUT\nthree\n";
    // The last one ends within a character.
    for left in [&b""[..], b"one\nMU", &pre.as_bytes()[..8]] {
        let s = Sandbox::new("cut-short");
        s.write(FILE, pre);
        let record = knowledge_architect_mutate::Record::at(s.record());
        record.claim().expect("claiming");
        record.write(FILE, pre, mutant, None).expect("writing");
        fs::remove_file(s.record().join("owner-pid")).expect("no owner");
        fs::write(s.root().join(FILE), left).expect("the damage");
        // Without the mark, somebody removed the end on purpose.
        let (_, out, code) = s.run_coded(&["restore"]);
        assert_eq!(code, 1, "{out}");
        assert_eq!(fs::read(s.root().join(FILE)).expect("reading"), left);
        fs::write(s.record().join("writing"), "").expect("the mark");
        let (_, out, code) = s.run_coded(&["restore"]);
        assert_eq!(code, 0, "{out}");
        assert_eq!(s.read(FILE), pre);
    }
}

// The end of the output says that a test failed, and nobody has read that far.
//
// The command writes from the background, so it ends even if the pipes cannot hold all of it. Linux
// gives a new pipe 8 KB and not 64 KB once the user has many open, for example with a browser or a game.
// The sleep lets it fill them first. The tool waits only a second for a writer that is not held up.
#[test]
fn a_verdict_says_that_the_output_was_cut_short() {
    use std::io::Read as _;
    let s = Sandbox::new("cut-output");
    s.write(FILE, BODY);
    let script = "{ head -c 100000 /dev/zero | tr '\\0' '\\n'; \
                  echo 'test result: FAILED. 1 passed; 1 failed;'; } & sleep 1";
    let mut run = child(
        s.root(),
        &args(&["--no-baseline", "--", "sh", "-c", script]),
    )
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null())
    .spawn()
    .expect("starting the run");
    let start = std::time::Instant::now();
    while !s.root().join(".git/knowledge-architect-mutate").exists() {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // The record goes once the file is back, without anybody reading.
    while s.record().exists() {
        assert!(start.elapsed().as_secs() < 40, "the file never came back");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mut out = String::new();
    let mut stdout = run.stdout.take().expect("the output");
    stdout.read_to_string(&mut out).expect("reading it");
    assert!(run.wait().expect("the run ends").success());
    let verdict = out.lines().find(|line| line.starts_with("src/f.rs: "));
    assert!(
        verdict.is_some_and(|line| line.contains("cut short")),
        "{verdict:?}"
    );
}

/// Signals, and a shell script that stands for a program. Windows has neither, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::process::{CommandExt, ExitStatusExt};

    #[test]
    fn a_command_ended_by_a_signal_gives_no_verdict() {
        let s = Sandbox::new("signal");
        s.write(FILE, BODY);
        let killed = ["--no-baseline", "--", "sh", "-c", "kill -9 $$"];
        let (_, out, code) = s.run_coded(&args(&killed));
        assert_eq!(code, 1, "{out}");
        assert!(
            out.contains("no verdict, the command was ended by signal 9"),
            "{out}"
        );
        assert!(!out.contains("caught"), "{out}");
        assert_eq!(s.read(FILE), BODY);
    }

    /// Stops a run while `waits_on` is in the file, and checks that it cleaned up after itself.
    /// Ctrl-C reaches every process of the terminal's group. A harness that stops a command may
    /// signal this process alone.
    fn interrupted((name, signal): (&str, i32), group: bool, waits_on: &str) {
        let case = format!("{name} {group} {waits_on}");
        let s = Sandbox::new("interrupted");
        s.write(FILE, BODY);
        let script = format!("grep -q {waits_on} src/f.rs || exit 0; touch waiting; exec sleep 20");
        let mut run = child(s.root(), &args(&["--", "sh", "-c", &script]))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .expect("starting the run");
        let start = std::time::Instant::now();
        while !s.root().join("waiting").exists() {
            assert!(
                start.elapsed().as_secs() < 30,
                "{case}: the command never ran"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let whom = format!("{}{}", if group { "-" } else { "" }, run.id());
        // By name, since the `kill` of macOS takes no number after `-s`.
        let sent = Command::new("kill")
            .args(["-s", name, "--", &whom])
            .status()
            .expect("kill runs");
        assert!(sent.success(), "{case}");
        let status = run.wait().expect("the run ends");
        // A shell goes on with its loop after a program that exits by itself.
        assert_eq!(status.signal(), Some(signal), "{case}");
        assert!(
            start.elapsed().as_secs() < 15,
            "{case}: it waited for the command"
        );
        assert_eq!(s.read(FILE), BODY, "{case}");
        assert!(!s.record().exists(), "{case}");
    }

    #[test]
    fn an_interrupted_run_puts_the_file_back_and_ends_by_the_signal() {
        for waits_on in ["SITE", "MUT"] {
            interrupted(("INT", 2), true, waits_on);
            interrupted(("TERM", 15), false, waits_on);
        }
    }

    /// Fails the restoring write as a full disk would, with a limit on the size of a file.
    /// Linux alone has `prlimit`, which sets it from outside.
    #[test]
    #[cfg(target_os = "linux")]
    fn a_failed_restore_is_repaired_by_a_later_one() {
        let s = Sandbox::new("no-space");
        let body = format!("SITE\n{}", "0123456789\n".repeat(2000));
        s.write(FILE, &body);
        let limit = "prlimit --pid $PPID --fsize=1000:1000";
        let run = child(s.root(), &args(&["--no-baseline", "--", "sh", "-c", limit]));
        // The signal that comes with the limit would end the run before the write fails.
        let mut ignoring = Command::new("sh");
        ignoring
            .args(["-c", "trap '' XFSZ; exec \"$@\"", "sh"])
            .arg(run.get_program())
            .args(run.get_args())
            .current_dir(s.root());
        for (name, value) in run.get_envs() {
            ignoring.env(name, value.expect("a value"));
        }
        let out = ignoring.output().expect("running the child");
        let text = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{text}");
        assert!(text.contains("cannot restore"), "{text}");
        assert!(s.read(FILE).len() < body.len(), "the write was cut short");
        let (ok, text) = s.run(&["restore"]);
        assert!(ok, "{text}");
        assert!(s.read(FILE) == body, "{text}");
    }

    /// Waits until the target holds `what`, and fails after `seconds`.
    #[track_caller]
    fn wait_for(s: &Sandbox, what: &str, seconds: u64) {
        let start = std::time::Instant::now();
        while !s.read(FILE).contains(what) {
            assert!(start.elapsed().as_secs() < seconds, "no {what} in the file");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    // On Windows the background process inherits the pipe that this test reads, per
    // `issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.
    #[test]
    fn a_background_process_that_goes_on_printing_does_not_hold_the_run() {
        let s = Sandbox::new("chatty");
        s.write(FILE, BODY);
        let start = std::time::Instant::now();
        let script = "(for i in $(seq 200); do echo tick; sleep 0.1; done) & exit 0";
        let (ok, out) = s.run(&args(&["--no-baseline", "--", "sh", "-c", script]));
        assert!(ok, "{out}");
        assert!(start.elapsed().as_secs() < 15, "{out}");
        assert_eq!(s.read(FILE), BODY);
    }

    // As under a pager. The command prints without end and nobody reads.
    #[test]
    fn a_stalled_reader_neither_fills_the_memory_nor_delays_the_restore() {
        let s = Sandbox::new("stalled");
        s.write(FILE, BODY);
        let mut run = child(s.root(), &args(&["--no-baseline", "--", "yes"]))
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("starting the run");
        wait_for(&s, "MUT", 10);
        std::thread::sleep(std::time::Duration::from_secs(1));
        if let Ok(status) = fs::read_to_string(format!("/proc/{}/status", run.id())) {
            let resident = status
                .lines()
                .find_map(|line| line.strip_prefix("VmRSS:"))
                .and_then(|size| size.split_whitespace().next()?.parse::<u64>().ok())
                .expect("the resident size in kB");
            assert!(resident < 100_000, "{resident} kB");
        }
        let sent = Command::new("kill").arg(run.id().to_string()).status();
        assert!(sent.expect("kill runs").success());
        // No more, since a run that waited for its reader would give up after ten seconds too.
        wait_for(&s, "SITE", 10);
        drop(run.stdout.take());
        let status = run.wait().expect("the run ends");
        assert_eq!(status.signal(), Some(15));
    }

    // What came before has filled the pipe, so the next line this tool prints waits too. The command
    // fills it only over the original, and prints nothing over the mutant. It writes from the
    // background, as in the test on an output cut short.
    #[test]
    fn a_line_of_our_own_that_nobody_reads_does_not_delay_the_restore() {
        for probe in [&["--build", "true"][..], &[]] {
            let s = Sandbox::new("own-line");
            s.write(FILE, BODY);
            let script = "grep -q MUT src/f.rs && exec sleep 60; \
                          head -c 100000 /dev/zero | tr '\\0' '\\n' & sleep 1";
            let mut words = probe.to_vec();
            words.extend(["--", "sh", "-c", script]);
            let mut run = child(s.root(), &args(&words))
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("starting the run");
            wait_for(&s, "MUT", 30);
            std::thread::sleep(std::time::Duration::from_millis(300));
            let sent = Command::new("kill").arg(run.id().to_string()).status();
            assert!(sent.expect("kill runs").success());
            wait_for(&s, "SITE", 30);
            drop(run.stdout.take());
            let status = run.wait().expect("the run ends");
            assert_eq!(status.signal(), Some(15), "{probe:?}");
        }
    }

    // A script stands for cargo, since a real one would build inside the test.
    #[test]
    fn cargo_test_that_selects_no_test_is_refused_or_gives_no_verdict() {
        let s = Sandbox::new("no-test");
        s.write(FILE, BODY);
        s.write(
            "stand-in",
            "#!/bin/sh\nn=0; [ \"$2\" = right ] && grep -q SITE src/f.rs && n=1\n\
             echo \"test result: ok. $n passed; 0 failed; 3 filtered out\"\n",
        );
        // Copied by another process, since a program this one has open for writing cannot be run.
        let made = Command::new("sh")
            .args(["-c", "cp stand-in cargo && chmod +x cargo"])
            .current_dir(s.root())
            .status()
            .expect("running sh");
        assert!(made.success());

        let (_, out, code) = s.run_coded(&args(&["--", "./cargo", "test", "wrong"]));
        assert_eq!(code, 2, "{out}");
        assert!(out.contains("runs no test"), "{out}");
        assert!(!out.contains("mutation applied"), "{out}");
        // The mutation itself can take the test away.
        let (_, out, code) = s.run_coded(&args(&["--", "./cargo", "test", "right"]));
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("no verdict, the command ran no test"), "{out}");
        assert_eq!(s.read(FILE), BODY);
    }
}
