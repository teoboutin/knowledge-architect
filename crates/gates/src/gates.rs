//! Running the gates: each gate in order, every byte of its output in a log, a distilled extract
//! of what failed, and one verdict from each gate's own result: a command's exit code, or git's answer on the
//! clean tree.
//!
//! The output and exit-code contract is `design@gates@verdict-from-each-gate-s-own-result`,
//! `design@gates@a-refusal-exits-two` and `design@gates@distill-over-full-logs`. Which gates a project runs is its own list, per
//! `design@gates@a-project-holds-its-gate-list`.

use crate::process::{announce, announcement, complain, run_captured, say, Completed, Spec};
use clap::Args;
use std::path::Path;
use std::process::ExitCode;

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

    /// The run before a merge: run the gates marked as merge checks, such as `rebased` and
    /// `clean`, and pass `--locked` as that flag does, per `design@gates@merge-checks-behind-one-flag`.
    #[arg(long)]
    pub merge_ready: bool,

    /// Hold the requirements CI holds and a local run does not: set [`CI_VAR`] in every command
    /// gate's environment, so a test that needs a tool a machine may lack fails without it instead of
    /// skipping, per `design@gates@ci-flag-for-ci-only-requirements`.
    #[arg(long)]
    pub ci: bool,
}

/// The variable `--ci` sets to `1` in every command gate's environment. A project's test that needs a tool
/// a machine may lack, such as a JavaScript runtime, reads it: set, the test fails without the tool;
/// unset, it skips.
pub const CI_VAR: &str = "KNOWLEDGE_ARCHITECT_CI";

/// What a failed gate shows on stdout, chosen from its full output. The log always holds every
/// byte, per `design@gates@distill-over-full-logs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Distiller {
    /// The output, whole: a report already meant to be read in full, such as a formatter's or the
    /// checker's.
    Whole,
    /// The output without cargo's build-progress lines, such as a linter's.
    WithoutProgress,
    /// libtest's output reduced to each failing binary's failures block, and each of cargo's
    /// `error:` lines with the lines that continue it: the rerun hint, the cause of a binary that
    /// died, such as by a signal, and the list of failed targets.
    /// An output with no failures block, such as a compile failure, passes through whole, minus
    /// cargo's progress lines, as [`Distiller::WithoutProgress`] shows it.
    Tests,
    /// An ancestry check that answers by its exit code alone: a silent failure is shown as the
    /// hint that HEAD does not contain `base`.
    Ancestry {
        /// The branch HEAD must contain, such as origin/main.
        base: String,
    },
}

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

/// What a gate checks: a closed set the library holds, per `design@gates@gate-checks-are-a-closed-set`.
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
    /// The working tree holds only what HEAD holds, as git answers it: no modified, staged or
    /// untracked file that no ignore rule covers, and no index entry marked assume-unchanged or
    /// skip-worktree, which `git status` does not report, per `design@gates@the-clean-gate`.
    ///
    /// What a caller meets:
    ///
    /// - it reads the whole worktree the project lies in, from its top, whatever directory of it
    ///   the project's root is;
    /// - it fails where git cannot answer, and while `GIT_INDEX_FILE` is set, which the git library
    ///   refuses for these questions;
    /// - it reads the project's ignore files and the clone's `.git/info/exclude`, never the
    ///   per-user ignore file, so a file only that file ignores fails it;
    /// - an untracked file inside a submodule does not fail it, and neither does an edit behind a
    ///   mark inside a submodule, whose own index it does not read;
    /// - it reads the tree once, when its gate runs, so a file a later gate writes is not seen;
    /// - every index entry a mark hides fails it, so a sparse checkout, which marks each entry
    ///   outside its cone skip-worktree, fails it on each such entry, and so does
    ///   `core.ignoreStat=true` on each entry git wrote into the index under it;
    /// - a file in the tree that no ignore rule covers fails it, a file the run's own report is
    ///   redirected into included;
    /// - it relies on an ignore rule covering the project's `target/`, where each gate that runs
    ///   before it, as `rebased` does in the recommended list, has written its log by the time it
    ///   reads the tree; without one, it fails on those logs and names the rule to add. A list that
    ///   runs it first meets only the logs of an earlier run.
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
            // First, with `clean`, because neither builds anything. Behind the flag because a
            // branch not yet rebased is normal while it is worked on, per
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
        // Before every gate that reads the files on disk, since their verdict is the commit's only
        // when the tree holds only what HEAD holds. It is read once: a file changed while the later
        // gates run is not seen.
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
        // Every rustdoc warning an error through the variable cargo reads before every other
        // source of rustdoc flags, so neither an exported `RUSTDOCFLAGS` nor an exported
        // `CARGO_ENCODED_RUSTDOCFLAGS` drops the deny, per `design@gates@doc-gate-denial`. Without
        // `--document-private-items`: a library's public items, and the private items too of a
        // binary target cargo documents, for which cargo enables that flag by default, per
        // `design@gates@doc-gate-item-scope`. After clippy: their cold costs are the same within
        // what one run shows, and clippy's extract is the fuller report on a missing doc, which
        // both gates report.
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
        // Plain on purpose: this is the verdict run, and CI runs it too. The gates only surface
        // libtest's own over-60-seconds warnings. `--no-fail-fast`, under the gates' own
        // `--fail-fast` too, is `design@gates@test-gate-runs-every-binary`.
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
/// `1` under `--ci`, per `design@gates@ci-flag-for-ci-only-requirements`.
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

/// Whether this run is a GitHub Actions job step, which the runner says by setting
/// `GITHUB_ACTIONS` to `true`. Two things follow, per `design@gates@gates-refuse-a-pipe`
/// and `design@gates@annotations-under-actions`: a pipe on stdout is accepted, and each gate
/// is wrapped in workflow commands.
fn under_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true")
}

/// A gate that ran to completion, with everything it said.
struct Outcome<'a> {
    gate: &'a Gate,
    success: bool,
    output: Vec<u8>,
}

impl Outcome<'_> {
    fn name(&self) -> &str {
        &self.gate.name
    }
}

/// Runs `gates` from the project `root`, writes every gate's full output under
/// `<root>/target/gates/`, prints one verdict line per gate and an extract per failure, and
/// returns the run's exit code: success when every gate ran and passed; 1 when a gate failed or
/// could not be started; 2 when the run refused before any gate, as it refuses to write its
/// report into a pipe outside GitHub Actions, or a log directory it cannot create, per
/// `design@gates@a-refusal-exits-two`.
pub fn run(root: &Path, gates: &[Gate], args: &GatesArgs) -> ExitCode {
    // Refused before any gate runs: the run's product is its exit code, and a pipe hands that
    // to the reader at the far end (`| tail` exits with tail's status in a shell without
    // `pipefail`) while a filter drops lines of a report that is already distilled, in any shell. A regular file passes, so `> log 2>&1`
    // stays available, and every gate's full output is under the root's target/gates/
    // whatever stdout was.
    //
    // Under Actions the reader is the runner, which takes the step's verdict from the exit
    // code of the shell, so the refusal's reason does not hold there and the stream stays live.
    let actions = under_actions();
    if stdout_is_a_pipe() && !actions {
        return abort(
            "a gates run does not write its report into a pipe: the reader would replace the exit \
             code the run exists to deliver, and a filter hides lines. Read it in the terminal \
             or redirect to a file outside the working tree or under an ignored target/, which \
             the clean gate does not count; each gate's full output is under target/gates/",
        );
    }
    let log_dir = root.join("target/gates");
    if let Err(error) = std::fs::create_dir_all(&log_dir) {
        return abort(&format!("cannot create {}: {error}", log_dir.display()));
    }

    let mut spawn_failure = false;
    let gates = selected(gates, args.merge_ready);
    let locked = locked(args);
    let outcomes = execute(
        &gates,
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
                } => run_captured(
                    &Spec {
                        program,
                        args: &gate_args(own_args, *resolves, locked),
                        envs: &gate_envs(envs, args.ci),
                        cwd: root,
                    },
                    args.full,
                ),
                Check::CleanTree => {
                    let done = crate::clean::clean_tree(root);
                    if args.full {
                        say(&String::from_utf8_lossy(&done.output));
                    }
                    Ok(done)
                }
            }
        },
        |outcome| {
            if let Err(error) = std::fs::write(log_path(&log_dir, outcome.name()), &outcome.output)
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
            if actions && !outcome.success {
                say(&error_annotation(outcome.name()));
            }
        },
        |gate, error| {
            spawn_failure = true;
            if actions {
                say("::endgroup::\n");
            }
            say(&format!("{:<10} could not run: {error}\n", gate.name));
            if actions {
                say(&error_annotation(&gate.name));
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

    for outcome in outcomes.iter().filter(|outcome| !outcome.success) {
        say(&extract(outcome));
    }

    if verdict(&outcomes) && !spawn_failure {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The error annotation a failed gate prints under Actions, which the job summary lists by the
/// gate's name.
fn error_annotation(name: &str) -> String {
    format!("::error title={name}::{name} FAILED; its full log is target/gates/{name}.log\n")
}

/// Runs each gate in order and reports it as it completes. A gate whose child cannot be
/// spawned at all goes to `failed_to_run` and produces no outcome; every gate that ran,
/// passing or not, produces one. With `fail_fast`, the first failed gate — or the first
/// that could not spawn — ends the run.
fn execute<'a>(
    gates: &[&'a Gate],
    fail_fast: bool,
    mut runner: impl FnMut(&Gate) -> std::io::Result<Completed>,
    mut report: impl FnMut(&Outcome),
    mut failed_to_run: impl FnMut(&Gate, &std::io::Error),
) -> Vec<Outcome<'a>> {
    let mut outcomes = Vec::new();
    for &gate in gates {
        match runner(gate) {
            Ok(done) => {
                let outcome = Outcome {
                    gate,
                    success: done.success,
                    output: done.output,
                };
                report(&outcome);
                let failed = !outcome.success;
                outcomes.push(outcome);
                if fail_fast && failed {
                    break;
                }
            }
            Err(error) => {
                failed_to_run(gate, &error);
                if fail_fast {
                    break;
                }
            }
        }
    }
    outcomes
}

/// The whole exit contract: true iff every gate that ran passed. Nothing about output
/// handling participates, per `design@gates@verdict-from-each-gate-s-own-result`.
fn verdict(outcomes: &[Outcome]) -> bool {
    outcomes.iter().all(|outcome| outcome.success)
}

fn verdict_line(outcome: &Outcome) -> String {
    if outcome.success {
        format!("{:<10} ok", outcome.name())
    } else {
        format!(
            "{:<10} FAILED    full log: target/gates/{}.log",
            outcome.name(),
            outcome.name()
        )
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
    let text = String::from_utf8_lossy(&outcome.output);
    let distilled = match &outcome.gate.distiller {
        Distiller::WithoutProgress => without_progress(&text),
        Distiller::Tests => distill_test(&text),
        // `merge-base --is-ancestor` answers "no" by its exit code alone and prints nothing.
        Distiller::Ancestry { base } if text.trim().is_empty() => ancestry_hint(base),
        // A formatter's and the checker's reports are already meant to be read whole.
        _ => text.into_owned(),
    };
    format!(
        "\n\u{2500}\u{2500} {} \u{2500}\u{2500} full log: target/gates/{}.log\n{}",
        outcome.name(),
        outcome.name(),
        distilled,
    )
}

/// Cargo's build-progress lines. These lines say what cargo is doing, not what is wrong,
/// and on a workspace build they are the bulk of a failing gate's output.
// Cargo writes each status verb right-aligned in a 12-column field, then a space, as
// `   Compiling` and ` Documenting`, so the match is on that field, never on the verb after the
// leading spaces are trimmed. A line another program wrote is kept unless its verb, too, ends at
// column 12: cargo prints a failed build script's output indented by two spaces, so a build
// script's `Generated ...` line starts at column 3 and stays in the extract.
fn is_progress(line: &str) -> bool {
    const VERBS: [&str; 13] = [
        "Compiling",
        "Checking",
        "Building",
        "Fresh",
        "Finished",
        "Downloading",
        "Downloaded",
        "Updating",
        "Locking",
        "Adding",
        "Blocking",
        "Documenting",
        "Generated",
    ];
    let (Some(field), Some(rest)) = (line.get(..12), line.get(12..)) else {
        return false;
    };
    rest.starts_with(' ') && VERBS.contains(&field.trim_start_matches(' '))
}

fn without_progress(text: &str) -> String {
    let mut kept = String::new();
    for line in text.lines().filter(|line| !is_progress(line)) {
        kept.push_str(line);
        kept.push('\n');
    }
    kept
}

/// The test gate's distiller. libtest prints one line per passing test; what needs acting
/// is each binary's `failures:` block, which carries the captured panics and the failing
/// names, through its closing `test result:` line — plus the `Running`/`Doc-tests` header
/// that says which binary it was, and each of cargo's own `error:` lines with the lines that
/// continue it: the `Caused by:` block of a binary that died, such as one aborted by a
/// signal, and the indented list of failed targets that `--no-fail-fast` prints last.
///
/// Anything without a `failures:` block — a compile failure, a format this function does
/// not know — passes through whole, minus progress lines. Unrecognized output is shown,
/// never hidden: the distiller's safe direction is over-reporting.
fn distill_test(text: &str) -> String {
    if !text.lines().any(|line| line.trim() == "failures:") {
        return without_progress(text);
    }
    let mut kept = String::new();
    let mut target: Option<&str> = None;
    let mut in_failures = false;
    // After an `error:` line outside a failures block, cargo continues it with blank lines,
    // a `Caused by:` line and indented lines; the next header or unindented line ends it.
    let mut in_error = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("Running ") || trimmed.starts_with("Doc-tests ") {
            target = Some(line);
            in_error = false;
            continue;
        }
        if in_error {
            if line.is_empty() || line == "Caused by:" || line.starts_with(' ') {
                kept.push_str(line);
                kept.push('\n');
                continue;
            }
            in_error = false;
        }
        if line.trim() == "failures:" && !in_failures {
            in_failures = true;
            if let Some(header) = target.take() {
                kept.push_str(header);
                kept.push('\n');
            }
        }
        if in_failures {
            kept.push_str(line);
            kept.push('\n');
            if line.starts_with("test result:") {
                in_failures = false;
                kept.push('\n');
            }
        } else if trimmed.starts_with("error:") {
            kept.push_str(line);
            kept.push('\n');
            in_error = true;
        }
    }
    kept
}

fn log_path(log_dir: &Path, name: &str) -> std::path::PathBuf {
    log_dir.join(format!("{name}.log"))
}

/// Stable libtest prints this for a test that crosses 60 seconds while others run
/// concurrently — a single-threaded run (`RUST_TEST_THREADS=1`) emits no such warning.
/// The gates surface those lines because a slow test is noticed when the suite drags, and
/// the warning is otherwise buried among hundreds of passing lines.
const SLOW_MARKER: &str = " has been running for over 60 seconds";

fn slow_tests(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_suffix(SLOW_MARKER)?.strip_prefix("test "))
        .collect()
}

/// What a silent ancestry failure tells the reader to run: `git fetch <remote> <branch>` when
/// the base reads as a remote's branch, such as origin/main.
fn ancestry_hint(base: &str) -> String {
    match base.split_once('/') {
        Some((remote, branch)) => format!(
            "HEAD does not contain {base}: run `git fetch {remote} {branch}` and rebase the \
             branch on it\n"
        ),
        None => format!("HEAD does not contain {base}: rebase the branch on it\n"),
    }
}

/// A run that could not start: a refusal before any gate ran. It exits 2, per
/// `design@gates@a-refusal-exits-two`.
fn abort(message: &str) -> ExitCode {
    complain(&format!("gates: {message}"));
    ExitCode::from(2)
}

/// Whether stdout is a FIFO: a shell pipe, or a harness capturing through one. A terminal, a
/// regular file and the null device are not. Outside unix nothing is asked and nothing is
/// refused.
#[cfg(unix)]
fn stdout_is_a_pipe() -> bool {
    use std::os::fd::AsFd;
    use std::os::unix::fs::FileTypeExt;
    std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .map(std::fs::File::from)
        .and_then(|file| file.metadata())
        .map(|metadata| metadata.file_type().is_fifo())
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn stdout_is_a_pipe() -> bool {
    false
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
        Outcome {
            gate,
            success,
            output: output.as_bytes().to_vec(),
        }
    }

    // The claim: a printed verdict covers the announce line of its gate, whatever the length of the
    // gate's name. Mutation checked: the width made 14, the width of a name of ten characters or
    // fewer; caught by the long name.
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

    // The claim behind `design@gates@verdict-from-each-gate-s-own-result`: one failed gate fails the run,
    // whichever position it holds. Mutation check: replacing `all` with a check of the
    // last outcome alone is caught by `one_failure_anywhere_fails_the_run`'s first case.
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

    #[test]
    fn no_gates_is_a_pass() {
        assert!(verdict(&[]));
    }

    // The claim: every gate runs whatever the earlier ones returned — the run-all default
    // of `design@gates@gates-run-all`. Mutation check: an early `break` on failure is caught by
    // the second gate's presence.
    #[test]
    fn a_failing_gate_does_not_stop_the_ones_after_it() {
        let (a, b) = (gate("a", Distiller::Whole), gate("b", Distiller::Whole));
        let gates = [&a, &b];
        let outcomes = execute(
            &gates,
            false,
            |_| {
                Ok(Completed {
                    output: Vec::new(),
                    success: false,
                })
            },
            |_| {},
            |_, _| panic!("nothing fails to spawn here"),
        );
        assert_eq!(
            outcomes.iter().map(|o| o.name()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    // The claim: fail-fast ends the run at the first failure — the later gate's runner is
    // never invoked. Mutation check: breaking after the loop body regardless of the flag
    // is caught by the run-all test above; ignoring the flag is caught here.
    #[test]
    fn fail_fast_stops_at_the_first_failure() {
        let (a, b) = (gate("a", Distiller::Whole), gate("b", Distiller::Whole));
        let gates = [&a, &b];
        let mut invoked = 0;
        let outcomes = execute(
            &gates,
            true,
            |_| {
                invoked += 1;
                Ok(Completed {
                    output: Vec::new(),
                    success: false,
                })
            },
            |_| {},
            |_, _| panic!("nothing fails to spawn here"),
        );
        assert_eq!(invoked, 1);
        assert_eq!(outcomes.len(), 1);
        assert_eq!(outcomes[0].name(), "a");
    }

    // The claim: a gate that cannot spawn is reported through its own channel and yields
    // no outcome, so it cannot be mistaken for a pass. Mutation check: pushing a
    // success-shaped outcome on spawn failure is caught by the emptiness assertion.
    #[test]
    fn a_gate_that_cannot_spawn_yields_no_outcome() {
        let a = gate("a", Distiller::Whole);
        let gates = [&a];
        let mut reported = Vec::new();
        let outcomes = execute(
            &gates,
            false,
            |_| Err(std::io::Error::other("no such program")),
            |_| panic!("nothing completes here"),
            |gate, _| reported.push(gate.name.clone()),
        );
        assert!(outcomes.is_empty());
        assert_eq!(reported, ["a"]);
    }

    /// The claim: the `check` gate judges the tree as committed, and
    /// never runs `check --fix`, which would rewrite a stale generated file and pass in CI a
    /// tree nobody committed. Mutation checked: adding `--fix` to the gate's arguments fails it.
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

    /// The claim: the recommended list is in cost order, keeps the rebase check and the clean tree
    /// behind `--merge-ready`, holds the range check over the branch's own commits, and runs the checker through
    /// the package and prefix it is given.
    ///
    /// A project's CI runs the list it builds from this one, so a silent reorder or a dropped
    /// gate is caught here rather than by a reader.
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

    // The claim, on the gate's configuration alone: the test gate passes `--no-fail-fast`, so
    // that its run is a complete work list, per `design@gates@gates-run-all`, and it resolves and
    // is distilled as a test run. That cargo then runs every test binary and doc-test past a
    // failing one is not observed here, since the test runs no cargo: the measurement recorded in
    // the commit "[gates, xtask, knowledge-architect] The test gate passes `--no-fail-fast`, so a
    // failing test binary leaves every other binary and doc-test a verdict" shows it, and
    // `test_extract_keeps_every_failing_binary_of_a_no_fail_fast_run` holds its output. Mutation
    // check: in `rust_project`,
    // `owned(&["test", "--workspace", "--no-fail-fast"])` made `owned(&["test", "--workspace"])`
    // is caught by the assertion on the arguments.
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

    // The claim, on the gate's configuration alone: the doc gate builds the workspace's
    // documentation without its dependencies, resolves, shows its failure without cargo's
    // progress lines, and sets `CARGO_ENCODED_RUSTDOCFLAGS` to `-D` and `warnings` joined by
    // 0x1f. That rustdoc then fails on a link that names nothing is not observed here, since the
    // test runs no rustdoc: the mutation run recorded in the commit
    // "[gates] The doc gate denies through `CARGO_ENCODED_RUSTDOCFLAGS`, which no exported
    // variable or configured flag outranks" shows it. Mutation checks: the variable made
    // `RUSTDOCFLAGS` set to `-D warnings`, and its value alone made `-D warnings`, each fail the
    // last assertion.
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

    // The claim: `--ci` adds `CI_VAR=1` to a gate's own variables, and without it a gate's
    // environment is its own variables alone. Mutation check: `if ci {` made `if true {` in
    // `gate_envs` fails the second assertion, and `if false {` the first.
    #[test]
    fn ci_adds_the_ci_variable_to_a_gate_s_own() {
        let own = [("OWN".to_string(), "x".to_string())];
        assert_eq!(gate_envs(&own, true), [("OWN", "x"), (CI_VAR, "1")]);
        assert_eq!(gate_envs(&own, false), [("OWN", "x")]);
    }

    // The claim: `--locked` goes before the first `--`, and only into a gate that resolves.
    // Mutation check: appending at the end is caught by the check gate's position assertion.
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

    // The claim: without `--merge-ready` the run keeps every gate but those marked
    // `merge_ready_only`, and with it keeps every gate. Mutation check: `|| true` added to the
    // filter of `selected`, which keeps the merge checks without the flag; caught.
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

    // The claim: the commands that resolve take `--locked` under `--locked` or `--merge-ready`,
    // and under neither do not. Mutation check: `args.locked || args.merge_ready` made
    // `args.locked || (args.merge_ready && false)`; caught.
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

    // The claim: the clippy distiller removes what cargo is doing and keeps what is
    // wrong, context lines included. Mutation check: an identity distiller is caught by
    // the absence assertions; one keyed on `error`/`warning` prefixes alone is caught by
    // the indented context line surviving.
    #[test]
    fn clippy_extract_drops_progress_and_keeps_diagnostics() {
        let text = concat!(
            "   Compiling clap v4.6.6\n",
            "    Checking xtask v0.0.0 (/repo/tools/xtask)\n",
            "error: unused variable: `phase`\n",
            "  --> crates/thaum-engine/src/turn.rs:88:9\n",
            "warning: this could be a `let` binding\n",
            "    Finished `dev` profile [unoptimized] target(s) in 1.17s\n",
        );
        let kept = without_progress(text);
        assert!(!kept.contains("Compiling"));
        assert!(!kept.contains("Checking"));
        assert!(!kept.contains("Finished"));
        assert!(kept.contains("error: unused variable: `phase`"));
        assert!(kept.contains("--> crates/thaum-engine/src/turn.rs:88:9"));
        assert!(kept.contains("warning: this could be a `let` binding"));
    }

    // The claim: a failing documentation build's extract keeps rustdoc's diagnostics and drops
    // the line cargo prints per crate documented and the one naming the generated pages.
    #[test]
    fn doc_extract_drops_documenting_and_generated_lines() {
        let text = concat!(
            " Documenting knowledge-architect-git v0.1.0 (/repo/crates/git)\n",
            "error: unresolved link to `Nowhere`\n",
            "  --> crates/git/src/lib.rs:3:22\n",
            "   Generated /repo/target/doc/knowledge_architect_git/index.html\n",
        );
        let kept = without_progress(text);
        assert!(!kept.contains("Documenting"), "{kept}");
        assert!(!kept.contains("Generated"), "{kept}");
        assert!(kept.contains("error: unresolved link to `Nowhere`"));
        assert!(kept.contains("--> crates/git/src/lib.rs:3:22"));
    }

    // The claim: a progress line is one whose verb cargo right-aligned in its 12-column field,
    // so a failed build script's output, which cargo indents by two spaces, stays in the extract
    // even where it starts with a verb. Mutation checks in `is_progress`: the field match made
    // `VERBS.iter().any(|verb| line.trim_start().starts_with(&format!("{verb} ")))` drops the
    // build script's line and fails the first assertion; `field.trim_start_matches(' ')` made
    // `field` drops no progress line and fails the last.
    #[test]
    fn a_build_script_line_starting_with_a_verb_stays_in_the_extract() {
        let text = concat!(
            "   Compiling bs v0.1.0 (/repo)\n",
            "error: failed to run custom build command for `bs v0.1.0 (/repo)`\n",
            "  --- stdout\n",
            "  Generated tables are missing key `alpha` in spec.toml\n",
        );
        let kept = without_progress(text);
        assert!(
            kept.contains("  Generated tables are missing key `alpha` in spec.toml"),
            "{kept}"
        );
        assert!(kept.contains("--- stdout"), "{kept}");
        assert!(!kept.contains("Compiling"), "{kept}");
    }

    const FAILING_SUITE: &str = "\
     Running unittests src/lib.rs (target/debug/deps/thaum_engine-abc123)

running 3 tests
test turn::tests::cr_500_1_phases_in_order ... ok
test turn::tests::first_strike_damage ... FAILED
test turn::tests::untap_is_simultaneous ... ok

failures:

---- turn::tests::first_strike_damage stdout ----
thread 'turn::tests::first_strike_damage' panicked at 'assertion failed'

failures:
    turn::tests::first_strike_damage

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p thaum-engine --lib`
";

    // The claim: the test distiller keeps the whole failures block — captured panic,
    // failing names, result line — the binary header attributing it, and cargo's rerun
    // hint, and drops the per-test lines of passing tests. Mutation checks: an identity
    // distiller is caught by the `... ok` absence; ending the block at the first blank
    // line instead of `test result:` is caught by the names-list assertion; dropping the
    // header scan is caught by the `Running` assertion.
    #[test]
    fn test_extract_keeps_failures_blocks_and_their_binary() {
        let kept = distill_test(FAILING_SUITE);
        assert!(kept.contains("Running unittests src/lib.rs"));
        assert!(kept.contains("panicked at 'assertion failed'"));
        assert!(kept.contains("    turn::tests::first_strike_damage"));
        assert!(kept.contains("test result: FAILED."));
        assert!(kept.contains("error: test failed, to rerun pass `-p thaum-engine --lib`"));
        assert!(!kept.contains("... ok"));
    }

    // The claim: only the binary that owns a failures block is named; a binary whose
    // tests all passed contributes nothing. Mutation check: pushing every header rather
    // than the pending one is caught by the passing binary's absence.
    #[test]
    fn test_extract_names_only_the_failing_binary() {
        let text = format!(
            "     Running unittests src/main.rs (target/debug/deps/mutate-def456)\n\n\
             running 1 test\ntest all_good ... ok\n\n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\
             {FAILING_SUITE}"
        );
        let kept = distill_test(&text);
        assert!(!kept.contains("mutate-def456"));
        assert!(kept.contains("thaum_engine-abc123"));
    }

    // The output of `cargo test --no-fail-fast`, taken with cargo 1.98.0 over two test binaries,
    // `a` aborted by a signal and `b` with a failing test, cut to them, with a third binary `c`
    // written in `b`'s shape, and the target list and the paths edited to match.
    const NO_FAIL_FAST_SUITE: &str = "\
     Running tests/a.rs (target/debug/deps/a-2e7c767c0d7db909)

running 1 test
error: test failed, to rerun pass `--test a`

Caused by:
  process didn't exit successfully: `target/debug/deps/a-2e7c767c0d7db909` (signal: 6, SIGABRT: process abort signal)
     Running tests/b.rs (target/debug/deps/b-89b8a120e02a3954)

running 1 test
test fails ... FAILED

failures:

---- fails stdout ----
assertion `left == right` failed: b fails

failures:
    fails

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test b`
     Running tests/c.rs (target/debug/deps/c-0f1e2d3c4b5a6978)

running 2 tests
test passes ... ok
test also_fails ... FAILED

failures:

---- also_fails stdout ----
assertion `left == right` failed: c fails

failures:
    also_fails

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test c`
   Doc-tests pkg

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 3 targets failed:
    `--test a`
    `--test b`
    `--test c`
";

    // The claim: over the output of a run that went on past a failing binary, the test
    // distiller keeps every binary's failures block with its header, the cause of a binary
    // that died before any block, and the list of failed targets, and drops what passed.
    // Mutation checks: keeping only the first failures block, `if line.trim() ==
    // "failures:" && !in_failures` made `... && !in_failures && kept.is_empty()`, is
    // caught by the `c fails` assertion; never entering an error's continuation,
    // `in_error = true;` made `in_error = false;`, is caught by the `SIGABRT` assertion.
    #[test]
    fn test_extract_keeps_every_failing_binary_of_a_no_fail_fast_run() {
        let kept = distill_test(NO_FAIL_FAST_SUITE);
        assert!(kept.contains("Caused by:"), "{kept}");
        assert!(kept.contains("SIGABRT: process abort signal"), "{kept}");
        assert!(kept.contains("Running tests/b.rs"), "{kept}");
        assert!(kept.contains("b fails"), "{kept}");
        assert!(kept.contains("Running tests/c.rs"), "{kept}");
        assert!(kept.contains("c fails"), "{kept}");
        assert!(
            kept.contains(
                "error: 3 targets failed:\n    `--test a`\n    `--test b`\n    `--test c`\n"
            ),
            "{kept}"
        );
        assert!(!kept.contains("... ok"), "{kept}");
        assert!(!kept.contains("running 0 tests"), "{kept}");
    }

    // The claim behind the fallback: output with no failures block — a compile failure —
    // passes through whole, minus progress, so nothing unrecognized is hidden. Mutation
    // check: returning an empty string when no block is found is caught by every
    // assertion here.
    #[test]
    fn test_extract_passes_a_compile_failure_through() {
        let text = "   Compiling thaum-engine v0.0.0\n\
                    error[E0308]: mismatched types\n\
                      --> crates/thaum-engine/src/turn.rs:12:5\n\
                    error: could not compile `thaum-engine` (lib) due to 1 previous error\n";
        let kept = distill_test(text);
        assert!(kept.contains("error[E0308]: mismatched types"));
        assert!(kept.contains("--> crates/thaum-engine/src/turn.rs:12:5"));
        assert!(kept.contains("could not compile"));
        assert!(!kept.contains("Compiling"));
    }

    #[test]
    fn fmt_and_check_extracts_pass_through_whole() {
        let check = gate("check", Distiller::Whole);
        let outcome = fake(&check, false, "some finding\nFAILED: 1 findings above\n");
        let shown = extract(&outcome);
        assert!(shown.contains("some finding"));
        assert!(shown.contains("FAILED: 1 findings above"));
    }

    // The claim: a silent ancestry failure is shown as the hint naming the base it was given.
    // Mutation check: a hint with a fixed branch name fails the base assertion.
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

    // The claim: exactly the tests libtest warned about are extracted, by name, and
    // ordinary passing or failing lines contribute nothing. Mutation check: matching on
    // the substring anywhere instead of the suffix would also catch the fixture's quoted
    // mention inside another line, which the last assertion plants.
    #[test]
    fn slow_tests_are_read_off_libtest_warnings() {
        let text = "\
running 3 tests
test soak::three_sides has been running for over 60 seconds
test soak::three_sides ... ok
test view::round_trip has been running for over 60 seconds
error: a line quoting \"test x has been running for over 60 seconds\" mid-sentence
";
        assert_eq!(slow_tests(text), ["soak::three_sides", "view::round_trip"]);
    }
}
