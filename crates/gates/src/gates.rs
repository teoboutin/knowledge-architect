//! Runs the gates in order, keeps their logs and prints the report.
//!
//! What a pass tells is `design@gates@verdict-from-each-gate-s-own-result`. What the report shows
//! is `design@gates@distill-over-full-logs`.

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
}

/// One gate of a project's list.
#[derive(Clone, Debug)]
pub struct Gate {
    /// The gate's name. Its log is `target/gates/<name>.log`, so two gates of one name would
    /// overwrite each other's.
    pub name: String,
    /// What the gate checks.
    pub check: Check,
    /// Whether the gate runs only under `--merge-ready`.
    pub merge_ready_only: bool,
    /// What the report shows if it fails.
    pub distiller: Distiller,
}

/// What a gate checks.
#[derive(Clone, Debug)]
pub enum Check {
    /// A command. The gate passes if it exits with success.
    Command {
        /// The program.
        program: String,
        /// Its arguments.
        args: Vec<String>,
        /// Variables to set for the command. Each replaces an inherited one of the same name.
        /// [`Spec`] lists what the command does not inherit, such as `GIT_INDEX_FILE`. A gate that
        /// needs one of those sets it here.
        envs: Vec<(String, String)>,
        /// Whether the command resolves dependencies. It then gets `--locked` when the run has
        /// `--locked` or `--merge-ready`.
        resolves: bool,
    },
    /// Git reports no change in the working tree: no modified, staged or untracked file, and no
    /// index entry marked assume-unchanged or skip-worktree, which `git status` does not show. The
    /// output names each path that fails it.
    ///
    /// - An ignored file passes. Those under `src`, `tests`, `benches` and `examples`, and any
    ///   `build.rs`, are named at the end of the report, since a build may need them and the commit
    ///   does not hold them.
    /// - It judges the whole worktree, even if the project is in a directory below its top.
    /// - It looks once. A file that a later gate writes is not seen.
    /// - It fails if Git cannot answer, and while `GIT_INDEX_FILE` is set.
    /// - It reads the project's ignore files and the clone's `.git/info/exclude`, and not the
    ///   user's own ignore file. A file that only the user ignores fails it.
    /// - In a submodule it sees another commit and changed tracked files. It sees no untracked file
    ///   there and no edit behind a mark.
    /// - It always fails in a sparse checkout, which marks every entry it leaves out, and with
    ///   `core.ignoreStat=true`.
    /// - The project has to ignore `target/`, since the logs are there. If you redirect the report
    ///   to a file in the tree, ignore that too.
    CleanTree,
}

/// How to run the checker of a project through Cargo.
#[derive(Clone, Copy, Debug)]
pub struct Checker<'a> {
    /// The package of the binary that holds the checker, such as `xtask`.
    pub package: &'a str,
    /// The arguments before the checker's own command, such as `["klarch"]`. Empty if there are
    /// none.
    pub prefix: &'a [&'a str],
}

/// The recommended gates of a Rust project that uses the checker, the cheap ones first. `base` is
/// the main branch as Git names it, such as `origin/main`. Add, remove or reorder gates in the list
/// you get.
///
/// | Gate | What it checks |
/// | --- | --- |
/// | `rebased`, `clean` | HEAD contains `base`, and the tree is clean. `--merge-ready` only. |
/// | `fmt` | The formatting |
/// | `check`, `commits` | The documents, and the commits of the branch |
/// | `clippy` | Clippy, with warnings denied |
/// | `doc` | The documentation, with rustdoc's warnings denied |
/// | `test` | The tests |
///
/// The `doc` gate ignores the rustdoc flags of your configuration and environment. It denies
/// warnings through `CARGO_ENCODED_RUSTDOCFLAGS`, and Cargo then reads no other source of flags. If
/// your documentation needs a flag, add it to that variable in the gate's `envs`, with the byte
/// 0x1f between arguments, as in `"-D\u{1f}warnings\u{1f}--cfg\u{1f}docsrs"`.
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
            // Only before a merge, since a branch behind main is normal while it is worked on. See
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
        // Before the gates that read the files, since what they judge should be the commit. It looks
        // once, so a file that a later gate changes is not seen.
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
        // The package and not the alias `cargo klarch`, which a project may not have.
        gate(
            "check",
            "cargo",
            checker_args(&["check"]),
            true,
            Distiller::Whole,
        ),
        // After `check`, which builds the binary that this one runs. With the base from a manifest
        // that declares none, `commits` would pass and say that it left out the search for SHAs of
        // the branch. Nobody sees what a gate that passed has printed.
        gate(
            "commits",
            "cargo",
            checker_args(&["commits", &range, "--base", base]),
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
        // Keep this variable. With `RUSTDOCFLAGS` a caller's environment can switch the denial off,
        // see `design@gates@doc-gate-denial`. After `clippy`, which explains a missing comment
        // better when both report it.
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
        // Without `--no-fail-fast` Cargo hides every test binary after the first that fails, per
        // `design@gates@gates-run-all`. The run's own `--fail-fast` does not change that.
        gate(
            "test",
            "cargo",
            owned(&["test", "--workspace", "--no-fail-fast"]),
            true,
            Distiller::Tests,
        ),
    ]
}

/// The gates of this run. The merge checks take part only with `--merge-ready`.
fn selected(gates: &[Gate], merge_ready: bool) -> Vec<&Gate> {
    gates
        .iter()
        .filter(|gate| merge_ready || !gate.merge_ready_only)
        .collect()
}

/// `--merge-ready` implies `--locked`, since a merged commit would lack a change that a gate made
/// to `Cargo.lock`.
fn locked(args: &GatesArgs) -> bool {
    args.locked || args.merge_ready
}

/// A command's arguments, with `--locked` if the run asks for it and the command resolves
/// dependencies. It goes before the first `--`. After it, it would reach the program that Cargo
/// runs.
fn gate_args(args: &[String], resolves: bool, locked: bool) -> Vec<&str> {
    let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
    if locked && resolves {
        let at = args.iter().position(|a| *a == "--").unwrap_or(args.len());
        args.insert(at, "--locked");
    }
    args
}

/// Whether this is a step of GitHub Actions. Its log then marks each gate, per
/// `design@gates@distill-over-full-logs`.
fn under_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true")
}

/// How one gate ended. If you add a way, look at `passed` and `closing_line`, and at what `run`
/// logs and extracts. They name single variants, so the compiler does not ask.
#[derive(Debug)]
enum End {
    Passed,
    /// With the exit status of its command. The clean tree has no command.
    Failed(Option<ExitStatus>),
    /// Its command could not be started.
    NotStarted(std::io::Error),
}

/// A gate that this run reached, and what it said.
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

/// Runs `gates` from the project `root`. It writes the output of each to `<root>/target/gates/`,
/// prints a line for each and the useful part of what failed, and returns the exit code.
///
/// The code is success if every gate that ran passed. It is 1 if a gate failed or could not be
/// started, and 2 if none ran because the log directory cannot be created.
///
/// The last line of the report says `gates ok` or `gates FAILED` and names the gates that failed. A
/// report without it comes from a run that was stopped. The run first removes the logs that an
/// earlier run left for these gates, so a log that exists is its own. What a failed gate printed is
/// kept in `<root>/target/gates/failed/` as well, where later runs leave the last five of each gate.
pub fn run(root: &Path, gates: &[Gate], args: &GatesArgs) -> ExitCode {
    let actions = under_actions();
    let log_dir = root.join("target/gates");
    if let Err(error) = std::fs::create_dir_all(&log_dir) {
        return abort(&format!("cannot create {}: {error}", log_dir.display()));
    }

    for gate in gates {
        // The log of a gate that this run does not reach would look like its result.
        let _ = std::fs::remove_file(log_path(&log_dir, &gate.name));
    }

    let started = Instant::now();
    let mut logs = Vec::new();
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
                // The line of `announce` is meant to be overwritten, and the output of the gate
                // would overwrite it.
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
                        envs: &envs
                            .iter()
                            .map(|(name, value)| (name.as_str(), value.as_str()))
                            .collect::<Vec<_>>(),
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
                // Go on without the log. The verdict and the extract still give the result.
                complain(&format!(
                    "gates: could not write {}.log: {error}",
                    outcome.name()
                ));
            }
            // Name the copy at once, since a run can be stopped before the next gate ends.
            let mut shown = format!("{}.log", outcome.name());
            if matches!(outcome.end, End::Failed(_)) && !outcome.output.is_empty() {
                match keep_failure(&log_dir, outcome.name(), &outcome.output) {
                    Ok(file) => shown = format!("{FAILED}/{file}"),
                    Err(error) => complain(&format!(
                        "gates: could not keep the output of {} for later: {error}",
                        outcome.name()
                    )),
                }
            }
            // End the group first, or GitHub would fold the verdict away with it.
            if actions {
                say("::endgroup::\n");
            }
            say(&printed_verdict(outcome, &shown));
            if actions && !outcome.passed() {
                say(&error_annotation(outcome.name(), &shown));
            }
            logs.push(shown);
        },
    );

    // Nothing below can change an outcome, per `design@gates@verdict-from-each-gate-s-own-result`.
    for (test_outcome, log) in outcomes
        .iter()
        .zip(&logs)
        .filter(|(outcome, _)| outcome.gate.distiller == Distiller::Tests)
    {
        let text = String::from_utf8_lossy(&test_outcome.output);
        let slow = slow_tests(&text);
        if !slow.is_empty() {
            say(&format!(
                "slow tests {} over 60s: {} (full log: target/gates/{log})\n",
                slow.len(),
                slow.join(", "),
            ));
        }
    }

    for (outcome, log) in outcomes.iter().zip(&logs) {
        if matches!(outcome.end, End::Failed(_)) {
            say(&extract(outcome, log));
        }
    }

    // A clean tree can pass and still name ignored files that a build may need.
    for outcome in outcomes.iter().filter(|outcome| outcome.passed()) {
        if matches!(outcome.gate.check, Check::CleanTree) && !outcome.output.is_empty() {
            say(&format!("\n{}", String::from_utf8_lossy(&outcome.output)));
        }
    }

    // Keep it last, because agents read the end of a saved report.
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

/// The last line of the report: the verdict, the gates that failed and those that did not run.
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
    // The gates run in order, so the ones not reached are the last.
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

/// The error that GitHub Actions lists in the summary of the job.
fn error_annotation(name: &str, log: &str) -> String {
    format!("::error title={name}::{name} FAILED; its full log is target/gates/{log}\n")
}

/// Runs the gates in order and reports each as it ends. A gate that cannot be started counts as
/// failed. With `fail_fast` the first gate that does not pass ends the run.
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

/// Decides the exit code. Keep the output of the gates out of it, since a mistake in shortening it
/// must not turn a failure into a pass.
fn verdict(outcomes: &[Outcome]) -> bool {
    outcomes.iter().all(Outcome::passed)
}

/// `log` is where everything the gate printed is, below target/gates/. For a failed gate it is the
/// copy, so that the name is still right after the next run.
fn verdict_line(outcome: &Outcome, log: &str) -> String {
    let (name, took) = (outcome.name(), seconds(outcome.took));
    match &outcome.end {
        End::Passed => format!("{name:<10} ok        {took}"),
        End::Failed(status) => {
            let status = status.map_or(String::new(), |status| format!(", {status}"));
            format!("{name:<10} FAILED    {took}{status}, full log: target/gates/{log}")
        }
        End::NotStarted(error) => format!("{name:<10} could not run: {error}"),
    }
}

/// The verdict line, long enough to cover the line that announced the gate, whatever the length of
/// its name.
fn printed_verdict(outcome: &Outcome, log: &str) -> String {
    let width = announcement(outcome.name()).chars().count();
    format!("{:<width$}\n", verdict_line(outcome, log))
}

/// What the report shows of a failed gate. It only chooses what to print.
fn extract(outcome: &Outcome, log: &str) -> String {
    let text = plain(&String::from_utf8_lossy(&outcome.output));
    let distilled = match &outcome.gate.distiller {
        Distiller::WithoutProgress => without_progress(&text),
        Distiller::Tests => distill_test(&text),
        // `git merge-base --is-ancestor` prints nothing when the answer is no.
        Distiller::Ancestry { base } if text.trim().is_empty() => ancestry_hint(base),
        // A new `Distiller` also lands here until you give it an arm.
        _ => text,
    };
    format!(
        "\n\u{2500}\u{2500} {} \u{2500}\u{2500} full log: target/gates/{log}\n{distilled}",
        outcome.name(),
    )
}

/// The directory in the log directory where the output of failed gates is kept.
const FAILED: &str = "failed";

/// How many failures of one gate are kept. A test that fails at random is followed by other
/// failures before anyone looks for its output, so one would be too few.
const KEPT_FAILURES: u64 = 5;

/// Keep what a failed gate printed where the next run does not remove it, per
/// `design@gates@distill-over-full-logs`, and return the name of the file, `<gate>-<number>.log`.
/// A number is not used again while a later one is there. Older files of the gate go.
fn keep_failure(log_dir: &Path, name: &str, output: &[u8]) -> std::io::Result<String> {
    let dir = log_dir.join(FAILED);
    std::fs::create_dir_all(&dir)?;
    let mut numbers = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let file = entry?.file_name();
        let number = file
            .to_str()
            .and_then(|file| {
                file.strip_prefix(name)?
                    .strip_prefix('-')?
                    .strip_suffix(".log")
            })
            .and_then(|number| number.parse::<u64>().ok());
        numbers.extend(number);
    }
    let next = numbers.iter().max().map_or(1, |last| last + 1);
    let file = |number: u64| format!("{name}-{number}.log");
    if let Err(error) = std::fs::write(dir.join(file(next)), output) {
        // A part of the output would push out a whole copy later.
        let _ = std::fs::remove_file(dir.join(file(next)));
        return Err(error);
    }
    for old in numbers.iter().filter(|old| *old + KEPT_FAILURES <= next) {
        // One that stays costs only its space.
        let _ = std::fs::remove_file(dir.join(file(*old)));
    }
    Ok(file(next))
}

fn log_path(log_dir: &Path, name: &str) -> std::path::PathBuf {
    log_dir.join(format!("{name}.log"))
}

/// Exits 2, since no gate ran.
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

    /// The parts of a gate that runs a command.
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

    /// On a terminal the verdict overwrites the line that announced the gate.
    #[test]
    fn a_printed_verdict_covers_the_announce_line() {
        for name in ["fmt", "clippy-x86_64-pc-windows-gnu"] {
            let gate = gate(name, Distiller::Whole);
            let printed = printed_verdict(&fake(&gate, true, ""), "a.log");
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

    /// The default run gives the complete list of what to repair.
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

    /// With `fail_fast` a gate that cannot start ends the run like a failure, and the run must not
    /// pass.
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

    /// `--fix` would repair a generated file here, and the gate would pass a tree that nobody
    /// committed.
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

    /// Projects build their list from this one, so a gate that disappears here disappears there
    /// too.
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
                "origin/main..HEAD",
                "--base",
                "origin/main"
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

    /// Denied in another way, the caller's environment can switch it off. See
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
        let log = "failed/clippy-3.log";
        assert!(verdict_line(&outcome, log).contains("target/gates/failed/clippy-3.log"));
        let shown = extract(&outcome, log);
        assert!(
            shown.contains("target/gates/failed/clippy-3.log"),
            "{shown}"
        );
        assert!(shown.contains("error: something"));
    }

    #[test]
    fn a_passing_gate_prints_ok_and_no_log_pointer() {
        let fmt = gate("fmt", Distiller::Whole);
        let outcome = fake(&fmt, true, "");
        let line = verdict_line(&outcome, "fmt.log");
        assert!(line.contains("ok"));
        assert!(!line.contains(".log"));
    }

    #[test]
    fn fmt_and_check_extracts_pass_through_whole() {
        let check = gate("check", Distiller::Whole);
        let outcome = fake(&check, false, "some finding\nFAILED: 1 findings above\n");
        let shown = extract(&outcome, "check.log");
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
        let shown = extract(&fake(&rebased, false, ""), "rebased.log");
        assert!(
            shown.contains("HEAD does not contain upstream/trunk"),
            "{shown}"
        );
        assert!(shown.contains("`git fetch upstream trunk`"), "{shown}");
    }
}
