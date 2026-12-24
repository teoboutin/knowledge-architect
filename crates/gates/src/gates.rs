//! Running the gates: each one in order, every byte of its output in a log, the useful part of what
//! failed, and one verdict from how each gate itself ended.
//!
//! What a run promises is `design@gates@verdict-from-each-gate-s-own-result`, and what it shows is
//! `design@gates@distill-over-full-logs`.

use crate::distill::{ancestry_hint, distill_test, plain, slow_tests, without_progress, Distiller};
use crate::process::{announce, announcement, capture, complain, say, Spec};
use clap::Args;
use std::path::Path;
use std::process::{ExitCode, ExitStatus};
use std::time::{Duration, Instant};

/// The gates' flags. A project's binary flattens them into its own `gates` command.
#[derive(Args, Debug, Default, Clone)]
pub struct GatesArgs {
    /// Stop at the first failing gate instead of running them all.
    #[arg(long)]
    pub fail_fast: bool,

    /// Additionally stream each command gate's raw output live while it runs, and print the clean
    /// gate's output once it completes, since that gate streams nothing.
    #[arg(long)]
    pub full: bool,

    /// Pass `--locked` to every gate that resolves dependencies.
    #[arg(long)]
    pub locked: bool,

    /// The run before a merge: also run the gates marked as merge checks, such as `rebased` and
    /// `clean`, and pass `--locked` as that flag does.
    #[arg(long)]
    pub merge_ready: bool,

    /// Hold the requirements CI holds and a local run does not: set [`CI_VAR`] in every command
    /// gate's environment, so a test that needs a tool a machine may lack fails without it instead of
    /// skipping.
    #[arg(long)]
    pub ci: bool,
}

/// The variable `--ci` sets to `1` in every command gate's environment. A project's test that needs a tool
/// a machine may lack, such as a JavaScript runtime, reads it: set, the test fails without the tool;
/// unset, it skips.
pub const CI_VAR: &str = "KNOWLEDGE_ARCHITECT_CI";

/// One gate: a name for the log file and the summary, what it checks, and how its failure is
/// shown.
#[derive(Clone, Debug)]
pub struct Gate {
    /// The gate's name, which names its log, `target/gates/<name>.log`.
    pub name: String,
    /// What the gate checks.
    pub check: Check,
    /// Whether the gate runs only under `--merge-ready`.
    pub merge_ready_only: bool,
    /// How a failure of this gate is shown.
    pub distiller: Distiller,
}

/// What a gate checks.
#[derive(Clone, Debug)]
pub enum Check {
    /// A command the gate runs: it passes when the command exits with success.
    Command {
        /// The program the gate runs.
        program: String,
        /// Its arguments.
        args: Vec<String>,
        /// Variables set in the child's environment, beside the one it inherits: a variable of the
        /// same name as an inherited one replaces its value.
        envs: Vec<(String, String)>,
        /// Whether the command resolves dependencies, and so takes `--locked` under `--locked` and
        /// under `--merge-ready`.
        resolves: bool,
    },
    /// Git reports no change in the working tree: no modified, staged or untracked file, and no
    /// index entry marked assume-unchanged or skip-worktree, which `git status` does not report.
    ///
    /// What a caller meets:
    ///
    /// - **An ignored file passes.** Those under `src`, `tests`, `benches` and `examples`, and any
    ///   `build.rs`, are named at the end of the report, since a build may need them and the commit
    ///   does not hold them.
    /// - It reads the whole worktree the project lies in, whatever directory of it the project is.
    /// - It reads the tree once, when its gate runs. A file that a later gate writes is not seen.
    /// - It fails where git cannot answer, and while `GIT_INDEX_FILE` is set.
    /// - It reads the project's ignore files and the clone's `.git/info/exclude`, never the user's own
    ///   ignore file, so a file only that one ignores fails it.
    /// - Inside a submodule it sees another commit and changed tracked files. It sees neither an
    ///   untracked file nor an edit behind a mark.
    /// - It always fails in a sparse checkout, which marks every entry it leaves out, and under
    ///   `core.ignoreStat=true`.
    /// - The project has to ignore `target/`, where the gates before this one have written their logs.
    ///   So does whoever redirects the report to a file in the tree.
    ///
    /// Its output names each path that fails it, under its cause.
    CleanTree,
}

/// How a Rust project runs its checker through cargo: the package whose binary is the checker,
/// and the arguments before the checker's command, if the binary takes the checker's commands
/// under a command of its own.
#[derive(Clone, Copy, Debug)]
pub struct Checker<'a> {
    /// The package of the binary that runs the checker, such as `xtask`.
    pub package: &'a str,
    /// The arguments before the checker's command, such as `["klarch"]`.
    pub prefix: &'a [&'a str],
}

/// The recommended gates of a Rust project that uses the checker, in cost order: the rebase
/// check and the clean tree, both behind `--merge-ready`, formatting, the document check, the commit messages of the branch,
/// clippy, the documentation build with rustdoc's warnings denied, and the tests. `base` is the
/// main branch as git names it, such as origin/main. A project adds, removes or reorders gates in
/// the list it is given.
///
/// The `doc` gate denies the warnings through its own `CARGO_ENCODED_RUSTDOCFLAGS`, set to `-D` and
/// `warnings` joined by the byte 0x1f. Cargo reads that variable first of its sources of rustdoc
/// flags and, while it is set, even empty, ignores `RUSTDOCFLAGS` and the project's configured
/// rustdoc flags; in the gate's child it replaces one the caller exported. So no flag the caller
/// exported or the project configured reaches rustdoc in that gate. A project whose documentation
/// needs a rustdoc flag of its own adds it to that variable in the doc gate's `envs`, after
/// `warnings`, each argument separated from the next by the byte 0x1f, as
/// `"-D\u{1f}warnings\u{1f}--cfg\u{1f}docsrs"`.
pub fn rust_project(checker: Checker, base: &str) -> Vec<Gate> {
    let owned = |args: &[&str]| args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    let checker_args = |command: &[&str]| {
        let mut args = owned(&["run", "-q", "--release", "-p", checker.package, "--"]);
        args.extend(owned(checker.prefix));
        args.extend(owned(command));
        args
    };
    let gate = |name: &str, program: &str, args: Vec<String>, resolves: bool, distiller| Gate {
        name: name.to_owned(),
        check: Check::Command {
            program: program.to_owned(),
            args,
            envs: Vec::new(),
            resolves,
        },
        merge_ready_only: false,
        distiller,
    };
    let range = format!("{base}..HEAD");
    vec![
        Gate {
            // First, with `clean`, because neither builds anything. Only before a merge, because a
            // branch behind main is normal while it is worked on, per
            // `design@gates@merge-checks-behind-one-flag`.
            merge_ready_only: true,
            ..gate(
                "rebased",
                "git",
                owned(&["merge-base", "--is-ancestor", base, "HEAD"]),
                false,
                Distiller::Ancestry {
                    base: base.to_owned(),
                },
            )
        },
        // Before every gate that reads the files on disk, since what they judge should be the
        // commit. It is read once: a file changed while the later gates run is not seen.
        Gate {
            name: "clean".to_owned(),
            check: Check::CleanTree,
            merge_ready_only: true,
            distiller: Distiller::Whole,
        },
        gate(
            "fmt",
            "cargo",
            owned(&["fmt", "--all", "--check"]),
            false,
            Distiller::Whole,
        ),
        // The explicit package form rather than a cargo alias, so the gate does not depend on
        // the alias file being present.
        gate(
            "check",
            "cargo",
            checker_args(&["check"]),
            true,
            Distiller::Whole,
        ),
        // The branch's own commits, each message and tree judged against that commit's tree.
        // It runs after `check` because that gate builds the binary this one invokes, and
        // before clippy because it is cheaper than a workspace lint pass.
        gate(
            "commits",
            "cargo",
            checker_args(&["commits", &range]),
            true,
            Distiller::Whole,
        ),
        gate(
            "clippy",
            "cargo",
            owned(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
            true,
            Distiller::WithoutProgress,
        ),
        // The variable Cargo reads before every other source of rustdoc flags, so nothing the caller
        // exported drops the denial, per `design@gates@doc-gate-denial`. After clippy, since clippy
        // reports a missing doc more fully and both report it.
        Gate {
            name: "doc".to_owned(),
            check: Check::Command {
                program: "cargo".to_owned(),
                args: owned(&["doc", "--workspace", "--no-deps"]),
                envs: vec![(
                    "CARGO_ENCODED_RUSTDOCFLAGS".to_owned(),
                    "-D\u{1f}warnings".to_owned(),
                )],
                resolves: true,
            },
            merge_ready_only: false,
            distiller: Distiller::WithoutProgress,
        },
        // `--no-fail-fast` even under the gates' own `--fail-fast`, per `design@gates@gates-run-all`.
        gate(
            "test",
            "cargo",
            owned(&["test", "--workspace", "--no-fail-fast"]),
            true,
            Distiller::Tests,
        ),
    ]
}

/// The gates this run executes: every gate, minus the merge checks unless the flag asks for them.
fn selected(gates: &[Gate], merge_ready: bool) -> Vec<&Gate> {
    gates
        .iter()
        .filter(|gate| merge_ready || !gate.merge_ready_only)
        .collect()
}

/// Whether the commands that resolve dependencies take `--locked`: under `--locked`, and under
/// `--merge-ready`, since at a merge `Cargo.lock` is committed, so a drift is what must fail, per
/// `design@gates@merge-checks-behind-one-flag`.
fn locked(args: &GatesArgs) -> bool {
    args.locked || args.merge_ready
}

/// A command's environment beside the one it inherits: its own variables, and [`CI_VAR`] set to
/// `1` under `--ci`. See `design@gates@ci-flag-for-ci-only-requirements`.
fn gate_envs(own: &[(String, String)], ci: bool) -> Vec<(&str, &str)> {
    let mut envs: Vec<(&str, &str)> = own.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    if ci {
        envs.push((CI_VAR, "1"));
    }
    envs
}

/// A command's arguments, with `--locked` inserted when asked for and the command resolves.
///
/// The flag is cargo's, so it goes before the first `--`: after it, it would be an argument
/// of the child cargo runs, which `check` and `clippy` would refuse or ignore.
fn gate_args(args: &[String], resolves: bool, locked: bool) -> Vec<&str> {
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    if locked && resolves {
        let at = args.iter().position(|a| *a == "--").unwrap_or(args.len());
        args.insert(at, "--locked");
    }
    args
}

/// Whether this run is a step of a GitHub Actions job, whose runner sets `GITHUB_ACTIONS` to `true`.
/// Its log then needs each gate marked, per `design@gates@distill-over-full-logs`.
fn under_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true")
}

/// How one gate ended.
#[derive(Debug)]
enum End {
    Passed,
    /// With what the system says of the end of its command, such as `exit status: 101`. The clean
    /// tree has no command, and nothing to say there.
    Failed(Option<ExitStatus>),
    /// Its command could not be started.
    NotStarted(std::io::Error),
}

/// A gate that this run reached, with everything it said.
struct Outcome<'a> {
    gate: &'a Gate,
    end: End,
    output: Vec<u8>,
    took: Duration,
}

impl Outcome<'_> {
    fn name(&self) -> &str {
        &self.gate.name
    }

    fn passed(&self) -> bool {
        matches!(self.end, End::Passed)
    }
}

/// Runs `gates` from the project `root`, writes every gate's full output under
/// `<root>/target/gates/`, prints one verdict line per gate and an extract per failure, and
/// returns the run's exit code: success when every gate ran and passed; 1 when a gate failed or
/// could not be started; 2 when no gate ran because the log directory cannot be created.
///
/// The last line of the report says `gates ok` or `gates FAILED` and names the gates that failed. A
/// report without it comes from a run that was stopped before its end. The logs an earlier run left
/// for these gates are removed first, so a log that exists is from this run.
pub fn run(root: &Path, gates: &[Gate], args: &GatesArgs) -> ExitCode {
    let actions = under_actions();
    let log_dir = root.join("target/gates");
    if let Err(error) = std::fs::create_dir_all(&log_dir) {
        return abort(&format!("cannot create {}: {error}", log_dir.display()));
    }

    for gate in gates {
        // A gate this run does not reach would otherwise show the log of an earlier one.
        let _ = std::fs::remove_file(log_path(&log_dir, &gate.name));
    }

    let started = Instant::now();
    let selected = selected(gates, args.merge_ready);
    let locked = locked(args);
    let outcomes = execute(
        &selected,
        args.fail_fast,
        |gate| {
            if actions {
                say(&format!("::group::{}\n", gate.name));
            }
            if args.full {
                // The live stream needs an attributing header; the self-erasing
                // announce would be swallowed by the first streamed line anyway.
                say(&format!(
                    "\n\u{2500}\u{2500} {} \u{2500}\u{2500}\n",
                    gate.name
                ));
            } else {
                announce(&gate.name);
            }
            match &gate.check {
                Check::Command {
                    program,
                    args: own_args,
                    envs,
                    resolves,
                } => {
                    let spec = Spec {
                        program,
                        args: &gate_args(own_args, *resolves, locked),
                        envs: &gate_envs(envs, args.ci),
                        cwd: root,
                    };
                    match capture(&spec, args.full) {
                        Ok((output, status)) if status.success() => (End::Passed, output),
                        Ok((output, status)) => (End::Failed(Some(status)), output),
                        Err(error) => (End::NotStarted(error), Vec::new()),
                    }
                }
                Check::CleanTree => {
                    let done = crate::clean::clean_tree(root);
                    if args.full {
                        say(&String::from_utf8_lossy(&done.output));
                    }
                    let end = if done.success {
                        End::Passed
                    } else {
                        End::Failed(None)
                    };
                    (end, done.output)
                }
            }
        },
        |outcome| {
            let started = !matches!(outcome.end, End::NotStarted(_));
            let log = log_path(&log_dir, outcome.name());
            if let Some(error) = started
                .then(|| std::fs::write(log, &outcome.output).err())
                .flatten()
            {
                // A lost log must not lose the run: the verdict and the extract still
                // carry the result, so report the loss and carry on.
                complain(&format!(
                    "gates: could not write {}.log: {error}",
                    outcome.name()
                ));
            }
            // The group ends before the verdict line, so the line stays visible with the
            // group folded; the error annotation follows it.
            if actions {
                say("::endgroup::\n");
            }
            say(&printed_verdict(outcome));
            if actions && !outcome.passed() {
                say(&error_annotation(outcome.name()));
            }
        },
    );

    // Everything from here to the exit reads the outcomes and cannot change them, per
    // `design@gates@verdict-from-each-gate-s-own-result`.
    for test_outcome in outcomes
        .iter()
        .filter(|outcome| outcome.gate.distiller == Distiller::Tests)
    {
        let text = String::from_utf8_lossy(&test_outcome.output);
        let slow = slow_tests(&text);
        if !slow.is_empty() {
            say(&format!(
                "slow tests {} over 60s: {} (full log: target/gates/{}.log)\n",
                slow.len(),
                slow.join(", "),
                test_outcome.name(),
            ));
        }
    }

    for outcome in &outcomes {
        if matches!(outcome.end, End::Failed(_)) {
            say(&extract(outcome));
        }
    }

    // A clean tree that passes says something only when there is a file the reader should know of.
    for outcome in outcomes.iter().filter(|outcome| outcome.passed()) {
        if matches!(outcome.gate.check, Check::CleanTree) && !outcome.output.is_empty() {
            say(&format!("\n{}", String::from_utf8_lossy(&outcome.output)));
        }
    }

    // Last, because agents read the end of a saved report.
    say(&closing_line(
        gates,
        &selected,
        &outcomes,
        started.elapsed(),
    ));
    if verdict(&outcomes) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The line that ends every report: the verdict, the gates that failed and those that did not run.
fn closing_line(list: &[Gate], selected: &[&Gate], outcomes: &[Outcome], took: Duration) -> String {
    if verdict(outcomes) {
        let passed = format!("\ngates ok: {} passed in {}", outcomes.len(), seconds(took));
        let left_out: Vec<&str> = list
            .iter()
            .filter(|gate| !selected.iter().any(|run| std::ptr::eq(*run, *gate)))
            .map(|gate| gate.name.as_str())
            .collect();
        return if left_out.is_empty() {
            passed + "\n"
        } else {
            format!(
                "{passed}; without --merge-ready, {} did not run\n",
                left_out.join(" and ")
            )
        };
    }
    let failed: Vec<String> = outcomes
        .iter()
        .filter(|outcome| !outcome.passed())
        .map(|outcome| match outcome.end {
            End::NotStarted(_) => format!("{} (could not run)", outcome.name()),
            _ => outcome.name().to_owned(),
        })
        .collect();
    // The gates run in order, so those not reached are the last ones.
    let not_reached: Vec<&str> = selected[outcomes.len()..]
        .iter()
        .map(|gate| gate.name.as_str())
        .collect();
    let mut line = format!("\ngates FAILED: {}", failed.join(", "));
    if !not_reached.is_empty() {
        line.push_str(&format!("; not run: {}", not_reached.join(", ")));
    }
    line + "\n"
}

fn seconds(took: Duration) -> String {
    format!("{:.1}s", took.as_secs_f64())
}

/// The error annotation a failed gate prints under Actions, which the job summary lists by the
/// gate's name.
fn error_annotation(name: &str) -> String {
    format!("::error title={name}::{name} FAILED; its full log is target/gates/{name}.log\n")
}

/// Runs each gate in order and reports it as it ends. A gate whose command cannot be started is
/// reported like the others and counts as failed. With `fail_fast` the first gate that does not pass
/// ends the run.
fn execute<'a>(
    gates: &[&'a Gate],
    fail_fast: bool,
    mut runner: impl FnMut(&Gate) -> (End, Vec<u8>),
    mut report: impl FnMut(&Outcome),
) -> Vec<Outcome<'a>> {
    let mut outcomes = Vec::new();
    for &gate in gates {
        let started = Instant::now();
        let (end, output) = runner(gate);
        let outcome = Outcome {
            gate,
            end,
            output,
            took: started.elapsed(),
        };
        report(&outcome);
        let stop = fail_fast && !outcome.passed();
        outcomes.push(outcome);
        if stop {
            break;
        }
    }
    outcomes
}

/// The whole exit contract: true iff every gate that ran passed. Nothing about output
/// handling participates, per `design@gates@verdict-from-each-gate-s-own-result`.
fn verdict(outcomes: &[Outcome]) -> bool {
    outcomes.iter().all(Outcome::passed)
}

fn verdict_line(outcome: &Outcome) -> String {
    let (name, took) = (outcome.name(), seconds(outcome.took));
    match &outcome.end {
        End::Passed => format!("{name:<10} ok        {took}"),
        End::Failed(status) => {
            let status = status.map_or(String::new(), |status| format!(", {status}"));
            format!("{name:<10} FAILED    {took}{status}, full log: target/gates/{name}.log")
        }
        End::NotStarted(error) => format!("{name:<10} could not run: {error}"),
    }
}

/// A gate's verdict line as it is printed, padded to the width of the announce line of that gate, so
/// overwriting it leaves no tail whatever the length of the name.
fn printed_verdict(outcome: &Outcome) -> String {
    let width = announcement(outcome.name()).chars().count();
    format!("{:<width$}\n", verdict_line(outcome))
}

/// What a failed gate shows on stdout: the gate's distiller over the full text, headed by
/// the log path. A distiller chooses what to print and nothing more, per
/// `design@gates@distill-over-full-logs`; the log always holds every byte.
fn extract(outcome: &Outcome) -> String {
    let text = plain(&String::from_utf8_lossy(&outcome.output));
    let distilled = match &outcome.gate.distiller {
        Distiller::WithoutProgress => without_progress(&text),
        Distiller::Tests => distill_test(&text),
        // `merge-base --is-ancestor` answers "no" by its exit code alone and prints nothing.
        Distiller::Ancestry { base } if text.trim().is_empty() => ancestry_hint(base),
        // A formatter's and the checker's reports are already meant to be read whole.
        _ => text,
    };
    format!(
        "\n\u{2500}\u{2500} {} \u{2500}\u{2500} full log: target/gates/{}.log\n{}",
        outcome.name(),
        outcome.name(),
        distilled,
    )
}

fn log_path(log_dir: &Path, name: &str) -> std::path::PathBuf {
    log_dir.join(format!("{name}.log"))
}

/// A run that could not start. It exits 2, which tells it from a gate that failed.
fn abort(message: &str) -> ExitCode {
    complain(&format!("gates: {message}"));
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(name: &str, distiller: Distiller) -> Gate {
        Gate {
            name: name.to_owned(),
            check: Check::Command {
                program: String::new(),
                args: Vec::new(),
                envs: Vec::new(),
                resolves: false,
            },
            merge_ready_only: false,
            distiller,
        }
    }

    /// The program, the arguments, the variables and the resolve flag of a gate that runs a
    /// command; a test that reaches another gate is wrong.
    fn command(gate: &Gate) -> (&str, &[String], &[(String, String)], bool) {
        match &gate.check {
            Check::Command {
                program,
                args,
                envs,
                resolves,
            } => (program, args, envs, *resolves),
            Check::CleanTree => panic!("{} runs no command", gate.name),
        }
    }

    fn the_list() -> Vec<Gate> {
        rust_project(
            Checker {
                package: "p",
                prefix: &[],
            },
            "origin/main",
        )
    }

    fn fake<'a>(gate: &'a Gate, success: bool, output: &str) -> Outcome<'a> {
        let end = if success {
            End::Passed
        } else {
            End::Failed(None)
        };
        ended(gate, end, output)
    }

    fn ended<'a>(gate: &'a Gate, end: End, output: &str) -> Outcome<'a> {
        Outcome {
            gate,
            end,
            output: output.as_bytes().to_vec(),
            took: Duration::from_millis(1234),
        }
    }

    /// On a terminal the verdict is printed over the line that announced the gate.
    #[test]
    fn a_printed_verdict_covers_the_announce_line() {
        for name in ["fmt", "clippy-x86_64-pc-windows-gnu"] {
            let gate = gate(name, Distiller::Whole);
            let printed = printed_verdict(&fake(&gate, true, ""));
            let line = printed.strip_suffix('\n').expect("a line");
            assert!(line.starts_with(&format!("{name:<10} ok")), "{printed:?}");
            assert!(line.len() >= announcement(name).len(), "{printed:?}");
        }
    }

    #[test]
    fn all_passing_gates_pass_the_run() {
        let (fmt, test) = (
            gate("fmt", Distiller::Whole),
            gate("test", Distiller::Tests),
        );
        let outcomes = [fake(&fmt, true, ""), fake(&test, true, "")];
        assert!(verdict(&outcomes));
    }

    #[test]
    fn one_failure_anywhere_fails_the_run() {
        let (fmt, test) = (
            gate("fmt", Distiller::Whole),
            gate("test", Distiller::Tests),
        );
        let first = [fake(&fmt, false, ""), fake(&test, true, "")];
        let last = [fake(&fmt, true, ""), fake(&test, false, "")];
        assert!(!verdict(&first));
        assert!(!verdict(&last));
    }

    /// The last line is what someone reads who looks at the end of a saved report.
    #[test]
    fn the_closing_line_names_what_failed_and_what_did_not_run() {
        let list: Vec<Gate> = ["rebased", "fmt", "check", "test"]
            .map(|name| gate(name, Distiller::Whole))
            .into();
        let took = Duration::from_millis(1234);
        let all: Vec<&Gate> = list.iter().collect();
        let failed = [
            fake(&list[0], true, ""),
            fake(&list[1], false, ""),
            ended(
                &list[2],
                End::NotStarted(std::io::Error::other("no such program")),
                "",
            ),
        ];
        assert_eq!(
            closing_line(&list, &all, &failed, took),
            "\ngates FAILED: fmt, check (could not run); not run: test\n"
        );
        let passed: Vec<Outcome> = list.iter().map(|gate| fake(gate, true, "")).collect();
        assert_eq!(
            closing_line(&list, &all, &passed, took),
            "\ngates ok: 4 passed in 1.2s\n"
        );
        assert_eq!(
            closing_line(&list, &all[1..], &passed[1..], took),
            "\ngates ok: 3 passed in 1.2s; without --merge-ready, rebased did not run\n"
        );
    }

    /// The default run gives a complete list of what to repair.
    #[test]
    fn a_failing_gate_does_not_stop_the_ones_after_it() {
        let (a, b) = (gate("a", Distiller::Whole), gate("b", Distiller::Whole));
        let outcomes = execute(
            &[&a, &b],
            false,
            |_| (End::Failed(None), Vec::new()),
            |_| {},
        );
        assert_eq!(
            outcomes.iter().map(|o| o.name()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    /// A gate that cannot start stops the run too, and it fails it. Such a gate once had no
    /// outcome, and only a separate flag kept the run from passing.
    #[test]
    fn fail_fast_stops_at_a_failure_and_at_a_gate_that_cannot_start() {
        let (a, b) = (gate("a", Distiller::Whole), gate("b", Distiller::Whole));
        let ends: [fn() -> End; 2] = [
            || End::Failed(None),
            || End::NotStarted(std::io::Error::other("no such program")),
        ];
        for end in ends {
            let mut invoked = 0;
            let outcomes = execute(
                &[&a, &b],
                true,
                |_| {
                    invoked += 1;
                    (end(), Vec::new())
                },
                |_| {},
            );
            assert_eq!(invoked, 1);
            assert_eq!(outcomes.len(), 1);
            assert!(!verdict(&outcomes));
        }
    }

    /// With `--fix` it would repair a generated file and pass a tree that nobody committed.
    #[test]
    fn the_check_gate_runs_check_without_fix() {
        let gates = rust_project(
            Checker {
                package: "xtask",
                prefix: &["klarch"],
            },
            "origin/main",
        );
        let check = gates
            .iter()
            .find(|gate| gate.name == "check")
            .expect("a check gate");
        let (_, args, _, _) = command(check);
        assert_eq!(args.last().map(String::as_str), Some("check"));
        assert!(!args.iter().any(|arg| arg == "--fix"));
    }

    /// Projects build their list from this one, so a gate that disappears here disappears there.
    #[test]
    fn the_rust_list_is_in_cost_order_and_holds_the_range_check() {
        let gates = rust_project(
            Checker {
                package: "xtask",
                prefix: &["klarch"],
            },
            "origin/main",
        );
        let names: Vec<&str> = gates.iter().map(|gate| gate.name.as_str()).collect();
        assert_eq!(
            names,
            ["rebased", "clean", "fmt", "check", "commits", "clippy", "doc", "test"]
        );
        assert!(gates[..2].iter().all(|gate| gate.merge_ready_only));
        assert!(gates[2..].iter().all(|gate| !gate.merge_ready_only));
        assert!(matches!(gates[1].check, Check::CleanTree));
        assert_eq!(gates[1].distiller, Distiller::Whole);
        let commits = &gates[4];
        assert_eq!(
            command(commits).1,
            [
                "run",
                "-q",
                "--release",
                "-p",
                "xtask",
                "--",
                "klarch",
                "commits",
                "origin/main..HEAD"
            ]
        );
    }

    /// See `design@gates@gates-run-all`.
    #[test]
    fn the_test_gate_runs_every_binary() {
        let gates = the_list();
        let test = gates
            .iter()
            .find(|gate| gate.name == "test")
            .expect("a test gate");
        let (program, args, envs, resolves) = command(test);
        assert_eq!(program, "cargo");
        assert_eq!(args, ["test", "--workspace", "--no-fail-fast"]);
        assert!(resolves);
        assert!(!test.merge_ready_only);
        assert_eq!(test.distiller, Distiller::Tests);
        assert!(envs.is_empty());
    }

    /// Another way to deny the warnings can be switched off by the caller's environment. See
    /// `design@gates@doc-gate-denial`.
    #[test]
    fn the_doc_gate_denies_rustdoc_warnings() {
        let gates = the_list();
        let doc = gates
            .iter()
            .find(|gate| gate.name == "doc")
            .expect("a doc gate");
        let (program, args, envs, resolves) = command(doc);
        assert_eq!(program, "cargo");
        assert_eq!(args, ["doc", "--workspace", "--no-deps"]);
        assert!(resolves);
        assert!(!doc.merge_ready_only);
        assert_eq!(doc.distiller, Distiller::WithoutProgress);
        assert_eq!(
            envs,
            [(
                "CARGO_ENCODED_RUSTDOCFLAGS".to_owned(),
                "-D\u{1f}warnings".to_owned()
            )]
        );
    }

    #[test]
    fn ci_adds_the_ci_variable_to_a_gate_s_own() {
        let own = [("OWN".to_string(), "x".to_string())];
        assert_eq!(gate_envs(&own, true), [("OWN", "x"), (CI_VAR, "1")]);
        assert_eq!(gate_envs(&own, false), [("OWN", "x")]);
    }

    /// After `--` it would be an argument of the program that Cargo runs.
    #[test]
    fn locked_goes_before_the_separator_of_a_resolving_gate() {
        let gates = the_list();
        let (_, args, _, resolves) = command(&gates[3]);
        let check = gate_args(args, resolves, true);
        assert_eq!(
            check[..6],
            ["run", "-q", "--release", "-p", "p", "--locked"]
        );
        let (_, args, _, resolves) = command(&gates[2]);
        assert!(!gate_args(args, resolves, true).contains(&"--locked"));
    }

    #[test]
    fn the_merge_checks_run_under_the_flag_alone() {
        let names = |gates: Vec<&Gate>| gates.iter().map(|g| g.name.clone()).collect::<Vec<_>>();
        let list = the_list();
        assert_eq!(
            names(selected(&list, false)),
            ["fmt", "check", "commits", "clippy", "doc", "test"]
        );
        assert_eq!(
            names(selected(&list, true)),
            ["rebased", "clean", "fmt", "check", "commits", "clippy", "doc", "test"]
        );
    }

    #[test]
    fn the_merge_flag_implies_locked() {
        let args = |locked, merge_ready| GatesArgs {
            locked,
            merge_ready,
            ..GatesArgs::default()
        };
        assert!(!locked(&args(false, false)));
        assert!(locked(&args(true, false)));
        assert!(locked(&args(false, true)));
    }

    #[test]
    fn a_failed_gate_names_its_log_in_both_lines() {
        let clippy = gate("clippy", Distiller::WithoutProgress);
        let outcome = fake(&clippy, false, "error: something\n");
        assert!(verdict_line(&outcome).contains("target/gates/clippy.log"));
        assert!(extract(&outcome).contains("target/gates/clippy.log"));
        assert!(extract(&outcome).contains("error: something"));
    }

    #[test]
    fn a_passing_gate_prints_ok_and_no_log_pointer() {
        let fmt = gate("fmt", Distiller::Whole);
        let outcome = fake(&fmt, true, "");
        let line = verdict_line(&outcome);
        assert!(line.contains("ok"));
        assert!(!line.contains(".log"));
    }

    #[test]
    fn fmt_and_check_extracts_pass_through_whole() {
        let check = gate("check", Distiller::Whole);
        let outcome = fake(&check, false, "some finding\nFAILED: 1 findings above\n");
        let shown = extract(&outcome);
        assert!(shown.contains("some finding"));
        assert!(shown.contains("FAILED: 1 findings above"));
    }

    #[test]
    fn a_silent_ancestry_failure_names_its_base() {
        let rebased = gate(
            "rebased",
            Distiller::Ancestry {
                base: "upstream/trunk".to_owned(),
            },
        );
        let shown = extract(&fake(&rebased, false, ""));
        assert!(
            shown.contains("HEAD does not contain upstream/trunk"),
            "{shown}"
        );
        assert!(shown.contains("`git fetch upstream trunk`"), "{shown}");
    }
}
