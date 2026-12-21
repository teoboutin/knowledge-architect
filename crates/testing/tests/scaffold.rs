//! The scaffold templates that are not Rust, checked by what `klarch init` writes
//! from them, per `design@create@rust-scaffold`: the workspace, the maintenance crate's
//! manifest and the cargo configuration must build and run the checker, and the CI workflow's
//! gates command must parse as the gates library declares its flags.

use std::path::Path;
use std::process::{Command, ExitCode};

use clap::Parser;
use knowledge_architect::cli::{self, InitArgs};
use knowledge_architect_gates::GatesArgs;

// This target links no library of its package, so it reads the variable itself.
const _: Option<&str> = option_env!("KNOWLEDGE_ARCHITECT_CHECKOUT");

/// A cargo command in `dir`, offline, building into `target`, with none of the variables cargo set
/// for this test's own build, which would describe this workspace rather than the scaffold. The
/// toolchain this test runs under is kept, through rustup's own variable.
///
/// `target` is the caller's, since the scaffold's own one, which its `.gitignore` covers, would put
/// the build in the temporary directory with the scaffold.
fn cargo_into(dir: &Path, target: &Path, args: &[&str]) -> std::process::Output {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    for (key, _) in std::env::vars_os() {
        let key = key.to_string_lossy();
        if key.starts_with("CARGO_") && key != "CARGO_HOME" {
            command.env_remove(&*key);
        }
    }
    command
        .args(args)
        .current_dir(dir)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("cargo runs")
}

/// A project written by `init` builds against this workspace's crates, and its
/// `cargo klarch check` passes: a change to the gates library or `check` that the shipped
/// snippets do not follow fails it, per `design@create@rust-scaffold`. Once the
/// project's pin names another version, its `cargo klarch history` exits 2, while in a repository
/// of its own nested in the project, and in one outside every project, it runs. Mutations checked,
/// in `path@create@src/scaffold/xtask-main.rs`: the guard
/// `if cli::history_without_manifest(&found) =>` made `if true =>`, which hands `history` to
/// `cli::history` before the refusals; made `if false =>`, which refuses it in the nested
/// repository; and made `if cli::history_without_manifest(&found) && found.is_ok() =>`, which
/// refuses it outside every project alone; each caught. The MCP server
/// starts and accepts EOF. Mutation checked by omitting the MCP dispatch arm.
// It runs in the default suite while it takes at most 60 seconds on the owner's workstation, a
// threshold the owner accepted; past it, it is marked ignored and where it runs goes to the owner.
#[test]
fn a_project_written_by_init_rust_builds_and_checks() {
    // The project sits in the temporary directory, outside this repository, and its build in the
    // target directory, on disk: the temporary directory is often held in memory, and the build
    // takes hundreds of megabytes of it. A fresh directory, so two runs do not meet.
    let scratch = tempfile::TempDir::with_prefix("klarch-scaffold-").expect("a scratch directory");
    let root = scratch.path().join("probe");
    // Cargo makes this directory when it builds the test, and not again once it is removed.
    let target_tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(target_tmp).expect("the target's directory for tests");
    let target = tempfile::TempDir::with_prefix_in("klarch-scaffold-", target_tmp)
        .expect("a target directory");
    let cargo = |dir: &Path, args: &[&str]| cargo_into(dir, target.path(), args);
    #[derive(Parser)]
    struct Init {
        #[command(flatten)]
        args: InitArgs,
    }
    let init =
        Init::try_parse_from(["init", root.to_str().expect("UTF-8")]).expect("the arguments parse");
    let code = cli::init(init.args, &[], &[], &[], &mut []).expect("init runs");
    assert_eq!(code, ExitCode::SUCCESS);

    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = workspace.canonicalize().expect("the workspace");
    let manifest = root.join("Cargo.toml");
    let mut text = std::fs::read_to_string(&manifest).expect("init wrote Cargo.toml");
    text.push_str(&format!(
        "\n[patch.crates-io]\nknowledge-architect = {{ path = {:?} }}\n\
         knowledge-architect-gates = {{ path = {:?} }}\n\
         knowledge-architect-mutate = {{ path = {:?} }}\n",
        workspace.join("crates/cli"),
        workspace.join("crates/gates"),
        workspace.join("crates/mutate"),
    ));
    std::fs::write(&manifest, text).expect("the patch is written");

    // The `x` alias builds the crate and names its own commands, which the CI workflow runs.
    let help = cargo(&root, &["x", "--help"]);
    assert!(
        help.status.success(),
        "{}",
        String::from_utf8_lossy(&help.stderr)
    );
    // The `mutate` command carries the mutation library's modes: with none it prints them and
    // exits 2, as clap does for a missing subcommand.
    let mutate = cargo(&root, &["x", "mutate"]);
    assert_eq!(
        mutate.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&mutate.stderr)
    );
    assert!(
        String::from_utf8_lossy(&mutate.stderr).contains("restore"),
        "{}",
        String::from_utf8_lossy(&mutate.stderr)
    );
    // And it reaches the library's `run`: from a subdirectory, `restore` finds the project's root
    // and reports no record.
    let sub = root.join("xtask");
    let restore = cargo(&sub, &["x", "mutate", "restore"]);
    assert!(
        restore.status.success()
            && String::from_utf8_lossy(&restore.stdout).contains("no mutation record"),
        "{}{}",
        String::from_utf8_lossy(&restore.stdout),
        String::from_utf8_lossy(&restore.stderr)
    );
    let check = cargo(&root, &["klarch", "check"]);
    let out = String::from_utf8_lossy(&check.stdout);
    assert!(
        check.status.success() && out.contains("PASSED: no findings"),
        "{out}{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let server = cargo(&root, &["klarch", "mcp"]);
    assert!(
        server.status.success() && server.stdout.is_empty(),
        "{}{}",
        String::from_utf8_lossy(&server.stdout),
        String::from_utf8_lossy(&server.stderr)
    );
    // The snippet hands `history` to `cli::history` only where no manifest is found: in a project
    // whose manifest pins another version, it meets the version refusal (C9 of the history
    // milestone's first slice, its second site).
    let pin = root.join("knowledge-architect.toml");
    let text = std::fs::read_to_string(&pin).expect("init wrote the manifest");
    let version = format!("checker-version = \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(text.contains(&version), "{text}");
    std::fs::write(&pin, text.replace(&version, "checker-version = \"0.0.1\""))
        .expect("the pin is moved");
    let history = cargo(
        &root,
        &["klarch", "history", "list-large-paths", "--base", "HEAD"],
    );
    let err = String::from_utf8_lossy(&history.stderr);
    assert_eq!(history.status.code(), Some(2), "{err}");
    assert!(err.contains("0.0.1"), "{err}");
    // It hands `history` to `cli::history` where no manifest of the repository is found: in a
    // repository of its own nested in the project, whose pin it then meets nowhere, and in one
    // outside every project, the binary the alias built run there. Each holds one empty commit,
    // so the range adds nothing and the run exits 1.
    let repository = |dir: &Path| {
        std::fs::create_dir_all(dir).expect("a directory");
        for args in [
            &["init", "-q"][..],
            &[
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "one",
            ][..],
        ] {
            let out = Command::new("git")
                .args(args)
                .current_dir(dir)
                .env_remove("GIT_DIR")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_WORK_TREE")
                .output()
                .expect("git runs");
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    };
    let inner = root.join("inner");
    repository(&inner);
    let nested = cargo(
        &inner,
        &["klarch", "history", "list-large-paths", "--base", "HEAD"],
    );
    assert_eq!(
        nested.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&nested.stderr)
    );
    let outside = scratch.path().join("outside");
    repository(&outside);
    let binary = target
        .path()
        .join("release")
        .join(format!("xtask{}", std::env::consts::EXE_SUFFIX));
    let alone = Command::new(&binary)
        .args(["klarch", "history", "list-large-paths", "--base", "HEAD"])
        .current_dir(&outside)
        .output()
        .expect("the maintenance binary runs");
    assert_eq!(
        alone.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&alone.stderr)
    );
}

/// The CI workflow's gates command parses as the gates library declares its flags: a flag the
/// library renamed or dropped fails here instead of in every project's CI.
#[test]
fn the_ci_workflow_runs_flags_the_gates_library_declares() {
    #[derive(Parser)]
    struct Gates {
        #[command(flatten)]
        args: GatesArgs,
    }
    let ci = include_str!("../../../crates/create/src/scaffold/ci.yml");
    // A step's command, never a comment that mentions it.
    let lines: Vec<&str> = ci
        .lines()
        .filter(|l| l.trim_start().starts_with("run:") && l.contains(" x gates"))
        .collect();
    assert_eq!(lines.len(), 1, "one step runs `x gates`: {lines:?}");
    let line = lines[0];
    let flags = line
        .split_once(" x gates")
        .map(|(_, rest)| rest.split_whitespace())
        .expect("words follow `x gates`");
    let parsed = Gates::try_parse_from(std::iter::once("gates").chain(flags));
    assert!(parsed.is_ok(), "{line}: {:?}", parsed.err());
}

/// The claim: the CI workflow the scaffold supplies has the shapes this project decided for it, the
/// default activity types of `pull_request` and no condition on the draft flag, one job `check` on
/// `ubuntu-latest`, the context a project's ruleset requires, and the gates command with
/// `--merge-ready` and `--ci`. The snippet holds no comment, so it is compared whole, line by
/// line, blank lines excepted. Mutations checked, each caught: the draft condition
/// `if: ${{ !github.event.pull_request.draft }}` added to the job; the line
/// `types: [opened, synchronize, reopened, ready_for_review]` added under `pull_request`; the job
/// renamed `gates`; `runs-on: windows-latest`; `--merge-ready` and `--ci` removed from the
/// command.
#[test]
fn the_ci_workflow_a_project_is_shown_runs_on_every_pull_request_on_linux() {
    let ci = include_str!("../../../crates/create/src/scaffold/ci.yml");
    let expected = "\
name: ci
on:
  pull_request:
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    timeout-minutes: 30
    steps:
      - uses: actions/checkout@v5
        with:
          ref: ${{ github.event.pull_request.head.sha }}
          fetch-depth: 0
      - name: Set the local integration base for the detached checkout
        run: git branch main origin/main
      - name: gates
        run: cargo --locked x gates --locked --fail-fast --merge-ready --full --ci
      - name: gate logs
        if: failure()
        uses: actions/upload-artifact@v7
        with:
          name: gate-logs
          path: target/gates/
";
    let lines = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim_end().to_string())
            .collect()
    };
    assert_eq!(lines(ci), lines(expected));
}
