//! The binary `klarch`: every command of the checker, with no extension registered, per
//! `design@cli@the-commands-are-a-library-module`.
//!
//! A project whose manifest declares only what the checker reads runs this. A project with a
//! subject of its own builds a binary that registers the extension for it.

use std::path::Path;
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@stderr-written-with-its-error-ignored`.
use std::io::Write as _;
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "klarch",
    version,
    about = "What a project's documents hold, and whether it still holds.",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: knowledge_architect::cli::Command,
}

fn main() -> ExitCode {
    // Parsed before the project is located, so `--help` answers from anywhere. clap exits 2 on
    // a parse failure, which is already the could-not-run code.
    let cli = Cli::parse();
    // Every library this binary links, once: its crate directory and package, the copies a
    // foreign build is looked for by, per `design@check@a-foreign-build-is-refused`, and the
    // directory of its Component where it exports one, under which the walk reads every string
    // literal as data, per `design@check@checker-directories-are-compiled-in`, and inside which
    // a mock project may pin `"fixture"`, per `design@check@installed-binary-version-check`. A
    // row's crate directory and package are still two names written by hand: the foreign-copy
    // tests of `path@testing@tests/binary.rs` seed each row's crate. The three lists the commands
    // take are read from these rows, in their order, so a library joins all three by one row.
    // The first row covers the binary too, since the two are one package.
    let library = |crate_dir: &str, package| knowledge_architect::cli::Library {
        crate_dir: std::path::PathBuf::from(crate_dir),
        package,
    };
    let linked = [
        (
            knowledge_architect::cli::this_library(),
            knowledge_architect::component_dir(),
        ),
        (
            library(
                knowledge_architect_check::CRATE_DIR,
                knowledge_architect_check::PACKAGE,
            ),
            knowledge_architect_check::component_dir(),
        ),
        (
            library(
                knowledge_architect_git::CRATE_DIR,
                knowledge_architect_git::PACKAGE,
            ),
            knowledge_architect_git::component_dir(),
        ),
        (
            library(
                knowledge_architect_cargo_reader::CRATE_DIR,
                knowledge_architect_cargo_reader::PACKAGE,
            ),
            knowledge_architect_cargo_reader::component_dir(),
        ),
        (
            library(
                knowledge_architect_model::CRATE_DIR,
                knowledge_architect_model::PACKAGE,
            ),
            knowledge_architect_model::component_dir(),
        ),
        (
            library(
                knowledge_architect_create::CRATE_DIR,
                knowledge_architect_create::PACKAGE,
            ),
            knowledge_architect_create::component_dir(),
        ),
        (
            library(
                knowledge_architect_query::CRATE_DIR,
                knowledge_architect_query::PACKAGE,
            ),
            knowledge_architect_query::component_dir(),
        ),
        (
            library(
                knowledge_architect_transcript::CRATE_DIR,
                knowledge_architect_transcript::PACKAGE,
            ),
            knowledge_architect_transcript::component_dir(),
        ),
        (
            library(
                knowledge_architect_worktree_pool::CRATE_DIR,
                knowledge_architect_worktree_pool::PACKAGE,
            ),
            knowledge_architect_worktree_pool::component_dir(),
        ),
        (
            library(
                knowledge_architect_history::CRATE_DIR,
                knowledge_architect_history::PACKAGE,
            ),
            knowledge_architect_history::component_dir(),
        ),
        (
            library(
                knowledge_architect_work::CRATE_DIR,
                knowledge_architect_work::PACKAGE,
            ),
            knowledge_architect_work::component_dir(),
        ),
        (
            library(
                knowledge_architect_agents::CRATE_DIR,
                knowledge_architect_agents::PACKAGE,
            ),
            knowledge_architect_agents::component_dir(),
        ),
        (
            library(
                knowledge_architect_methodology::CRATE_DIR,
                knowledge_architect_methodology::PACKAGE,
            ),
            knowledge_architect_methodology::component_dir(),
        ),
        (
            library(
                knowledge_architect_orchestration::CRATE_DIR,
                knowledge_architect_orchestration::PACKAGE,
            ),
            knowledge_architect_orchestration::component_dir(),
        ),
        (
            library(
                knowledge_architect_claude::CRATE_DIR,
                knowledge_architect_claude::PACKAGE,
            ),
            knowledge_architect_claude::component_dir(),
        ),
        (
            library(
                knowledge_architect_codex::CRATE_DIR,
                knowledge_architect_codex::PACKAGE,
            ),
            knowledge_architect_codex::component_dir(),
        ),
    ];
    let libraries: Vec<knowledge_architect::cli::Library> =
        linked.iter().map(|(library, _)| library.clone()).collect();
    let packages: Vec<&str> = libraries.iter().map(|library| library.package).collect();
    let dirs: Vec<&Path> = linked.iter().map(|(_, dir)| dir.as_path()).collect();
    // `init` makes the project the other commands locate, so it is dispatched first, and
    // `history` runs where no manifest of the repository is found, so it goes to `cli::history`
    // there, per `design@cli@init-is-handed-over-before-a-project-is-located` and
    // `design@cli@history-is-handed-over-where-no-manifest-of-the-repository-is-found`.
    let outcome = match cli.command {
        knowledge_architect::cli::Command::Mcp => {
            knowledge_architect::cli::mcp(&libraries, &packages, &dirs, &mut [])
        }
        knowledge_architect::cli::Command::Init(args) => {
            knowledge_architect::cli::init(args, &libraries, &packages, &dirs, &mut [])
        }
        command => match (command, knowledge_architect::cli::locate_typed()) {
            (knowledge_architect::cli::Command::History(args), found)
                if knowledge_architect::cli::history_without_manifest(&found) =>
            {
                knowledge_architect::cli::history(args, &libraries, &packages)
            }
            (command, found) => found.map_err(|e| e.to_string()).and_then(|manifest| {
                // A binary built from another checkout would judge this tree with that
                // checkout's code, so no command runs, per
                // `design@check@a-foreign-build-is-refused`.
                knowledge_architect::cli::refuse_a_foreign_build(
                    manifest.root(),
                    &libraries,
                    &packages,
                )?;
                // A binary of another version than the project pins would judge it by other
                // rules, or replace project files, per
                // `design@check@installed-binary-version-check`.
                knowledge_architect::cli::refuse_another_version(&manifest, &dirs)?;
                knowledge_architect::cli::run(command, &manifest, &dirs, &mut [])
            }),
        },
    };
    match outcome {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "error: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // clap's own consistency check over the whole derive, `check`'s commands flattened in:
    // two arguments claiming one name, a conflict naming an argument that does not exist. A
    // malformed declaration is otherwise found at the first invocation that reaches it, per
    // `design@cli@arguments-parse-through-clap`.
    #[test]
    fn cli_declaration_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    /// The claim: an argument nobody declared is refused while parsing, which exits 2, rather
    /// than ignored.
    #[test]
    fn an_unknown_argument_is_refused() {
        assert!(Cli::try_parse_from(["klarch", "check"]).is_ok());
        assert!(Cli::try_parse_from(["klarch", "check", "--only", "references"]).is_err());
        assert!(Cli::try_parse_from(["klarch", "no-such-command"]).is_err());
    }

    /// The claim: a required argument is required while parsing, on the command that declares it.
    #[test]
    fn id_requires_an_id_while_parsing() {
        assert!(Cli::try_parse_from(["klarch", "id"]).is_err());
        assert!(Cli::try_parse_from(["klarch", "id", "an-id"]).is_ok());
    }

    /// Contradictory selectors and incomplete rulings fail while parsing.
    /// Mutation probe removes the conflict between source and subject.
    #[test]
    fn grounding_combinations() {
        let parse = |args: &[&str]| Cli::try_parse_from([&["klarch"], args].concat());
        assert!(parse(&["orient"]).is_ok());
        assert!(parse(&[
            "inspect",
            "id",
            "--source",
            "digest",
            "--subject",
            "some-work"
        ])
        .is_err());
        assert!(parse(&["inspect", "id", "--subject", "some-work"]).is_ok());
        assert!(parse(&["resume", "id", "--question", "q", "--decision", "keep"]).is_err());
        assert!(parse(&["resume", "id", "--add-seed", "new"]).is_err());
        assert!(parse(&["ground", "--purpose", "design"]).is_err());
        assert!(parse(&["ground", "--purpose", "design", "--work", "spec.md"]).is_ok());
    }

    /// The claim: `worklist`'s combinations are refused while parsing, not only by `cli::run`'s
    /// conversion: both directories, neither, and a bound, a seed, a file of the work or a subject
    /// beside `--verify`, a commit of `--since` or a plan document of `--seeds-from` beside
    /// `--verify`; and a subject is refused while parsing where it is no id. Mutations checked:
    /// `conflicts_with` removed from `work`, from `subjects`, from `since` and from `seeds_from`,
    /// and `subject_id` made to accept every value that is not empty; each caught.
    #[test]
    fn worklist_combinations_are_refused_while_parsing() {
        let parse = |args: &[&str]| Cli::try_parse_from([&["klarch", "worklist"], args].concat());
        assert!(parse(&["--out", "d"]).is_ok());
        assert!(parse(&["--verify", "d"]).is_ok());
        assert!(parse(&[]).is_err());
        assert!(parse(&["--out", "d", "--verify", "d"]).is_err());
        assert!(parse(&["--verify", "d", "--bound", "5"]).is_err());
        assert!(parse(&["--verify", "d", "--seed", "s"]).is_err());
        assert!(parse(&["--verify", "d", "--work", "w.md"]).is_err());
        assert!(parse(&["--verify", "d", "--subject", "a-subject"]).is_err());
        assert!(parse(&["--verify", "d", "--since", "HEAD"]).is_err());
        assert!(parse(&["--verify", "d", "--seeds-from", "s.md"]).is_err());
        assert!(parse(&["--out", "d", "--since", "HEAD", "--seeds-from", "s.md"]).is_ok());
        assert!(parse(&["--out", "d", "--work", "w.md", "--subject", "a-subject"]).is_ok());
        assert!(parse(&["--out", "d", "--subject", "one"]).is_err());
        assert!(parse(&["--out", "d", "--subject", "Not-an-id"]).is_err());
    }

    /// The claim: `changelog` takes a package and `--from`, `--to` and `--package` beside it,
    /// and refuses while parsing a missing package or `--from`, a value of `--from` or `--to`
    /// that is no version, and a `--to` not above `--from`, with exit 2. Mutations checked, each
    /// caught: in `version` of `path@cli@src/cli/mod.rs`, `Version::parse(value).ok_or_else(` made
    /// `Version::parse(value).or(Version::parse("0.0.0")).ok_or_else(`; and in
    /// `ChangelogArgs::from_arg_matches`, the refusal `changelog_request(&args).map_err(` made
    /// `Ok::<(), String>(()).map_err(`, and its `.format(&mut command)` removed.
    #[test]
    fn changelog_takes_versions_checked_while_parsing() {
        let parse = |args: &[&str]| Cli::try_parse_from([&["klarch", "changelog"], args].concat());
        assert!(parse(&["p", "--from", "0.1.0"]).is_ok());
        assert!(parse(&[
            "p",
            "--from",
            "0.1.0",
            "--to",
            "0.2.0",
            "--package",
            "q",
            "--package",
            "r"
        ])
        .is_ok());
        assert!(parse(&["--from", "0.1.0"]).is_err());
        assert!(parse(&["p"]).is_err());
        for to in ["0.1.0", "0.0.9"] {
            let refused = parse(&["p", "--from", "0.1.0", "--to", to])
                .err()
                .expect("refused");
            assert_eq!(refused.exit_code(), 2, "{to}");
            let text = refused.to_string();
            assert!(text.contains("`--to` is not above `--from`"), "{text}");
            // One blank line before the usage, which names the subcommand.
            assert!(!text.contains("\n\n\n"), "{text}");
            assert!(text.contains("version\n\nUsage: changelog "), "{text}");
        }
        for bad in ["0.1", "v0.1.0", "0.1.0-rc.1", "01.0.0"] {
            assert!(parse(&["p", "--from", bad]).is_err(), "{bad}");
            assert!(
                parse(&["p", "--from", "0.1.0", "--to", bad]).is_err(),
                "{bad}"
            );
        }
    }

    /// The claim: `worktree`'s verbs are refused while parsing, not only by `cli::run`'s
    /// conversion: `take` with no agent or with an agent outside the pool's words, `release` with
    /// both a take id and `--force`, with neither, with `--force` and no slot, or with a take id of
    /// another shape than `take` prints, and `prune` with no `--unused-for`. Mutation checked, in
    /// the declaration of `WorktreeReleaseArgs` of `path@cli@src/cli/worktree.rs`:
    /// `value_parser = parse_take_id` removed; caught.
    #[test]
    fn worktree_combinations_are_refused_while_parsing() {
        let parse = |args: &[&str]| Cli::try_parse_from([&["klarch", "worktree"], args].concat());
        assert!(parse(&["take", "--agent", "a", "--agent", "b=full", "--at", "HEAD"]).is_ok());
        assert!(parse(&["take"]).is_err());
        assert!(parse(&["take", "--agent", "../a"]).is_err());
        assert!(parse(&["take", "--agent", "a=b=c"]).is_err());
        let t = "20261205-101530";
        assert!(parse(&["release", t]).is_ok());
        assert!(parse(&["release", t, "1", "2"]).is_ok());
        assert!(parse(&["release", "--force", "1", "2"]).is_ok());
        assert!(parse(&["release", t, "--force", "1"]).is_err());
        assert!(parse(&["release"]).is_err());
        assert!(parse(&["release", "--force"]).is_err());
        assert!(parse(&["release", t, "x"]).is_err());
        assert!(parse(&["release", "--", ".."]).is_err());
        assert!(parse(&["release", ""]).is_err());
        assert!(parse(&["list", "--json"]).is_ok());
        assert!(parse(&["prune", "--unused-for", "14"]).is_ok());
        assert!(parse(&["prune"]).is_err());
    }

    /// The claim: `history list-large-paths` takes a size with a K, M or G suffix and a base, and
    /// refuses while parsing a size of another shape. Mutation checked, in the declaration of
    /// `HistoryListLargePathsArgs` of `path@cli@src/cli/history.rs`: `value_parser = parse_size,`
    /// removed, which reads the size as a bare number; caught.
    #[test]
    fn history_sizes_are_checked_while_parsing() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from([&["klarch", "history", "list-large-paths"], args].concat())
        };
        assert!(parse(&[]).is_ok());
        assert!(parse(&["--min-bytes", "2M", "--base", "origin/main"]).is_ok());
        assert!(parse(&["--min-bytes", "100"]).is_ok());
        assert!(parse(&["--min-bytes", "1.5M"]).is_err());
        assert!(parse(&["--min-bytes", "2T"]).is_err());
        assert!(Cli::try_parse_from(["klarch", "history"]).is_err());
    }

    /// The claim: `history reword` takes `--message-for <commit> <file>`, repeated, or one commit
    /// with `--message-file <file>`, and refuses while parsing no message, a commit with no file,
    /// a file with no commit, the two forms mixed and a `--message-for` with one value; `backups`
    /// takes an age of days and full names, and refuses another age. Mutations checked, in the
    /// declaration of `HistoryRewordArgs` of `path@cli@src/cli/history.rs`: `.required(true)`
    /// removed from its group; `requires = "commit"` removed from `message_file`; the group made
    /// `.multiple(true)`, which admits the two forms together; and in
    /// `HistoryBackupsArgs`, `value_parser = parse_days` removed; each caught.
    #[test]
    fn history_reword_and_backups_arguments_are_checked_while_parsing() {
        let reword =
            |args: &[&str]| Cli::try_parse_from([&["klarch", "history", "reword"], args].concat());
        assert!(reword(&["--message-for", "a", "f", "--message-for", "b", "g"]).is_ok());
        assert!(reword(&["a", "--message-file", "f", "--base", "main", "--apply"]).is_ok());
        assert!(reword(&[]).is_err());
        assert!(reword(&["a"]).is_err());
        assert!(reword(&["--message-file", "f"]).is_err());
        assert!(reword(&["a", "--message-file", "f", "--message-for", "b", "g"]).is_err());
        assert!(reword(&["--message-for", "a"]).is_err());
        let backups =
            |args: &[&str]| Cli::try_parse_from([&["klarch", "history", "backups"], args].concat());
        assert!(backups(&[]).is_ok());
        assert!(backups(&[
            "--older-than",
            "30d",
            "--drop",
            "r",
            "--drop",
            "s",
            "--apply"
        ])
        .is_ok());
        assert!(backups(&["--older-than", "30"]).is_err());
    }

    /// The claim: the help of every command that can launch a worker names the cost, shell
    /// access and disposal, and the help of `worktree take`, `release` and `prune` names the
    /// discard of a slot's contents. Mutation checked: the sentence of `Resume` naming paid
    /// workers removed from `path@cli@src/cli/mod.rs`; caught.
    #[test]
    fn launching_and_discarding_commands_warn_in_their_help() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let about = |path: &[&str]| {
            let mut command = &cli;
            for name in path {
                command = command.find_subcommand(name).expect("a declared command");
            }
            command
                .get_long_about()
                .or(command.get_about())
                .map(ToString::to_string)
                .unwrap_or_default()
        };
        for name in ["review", "audit", "ground", "resume"] {
            let text = about(&[name]);
            assert!(text.contains("paid"), "{name}: {text}");
            assert!(text.contains("shell commands"), "{name}: {text}");
            assert!(text.contains("release discards"), "{name}: {text}");
        }
        for name in ["orient", "inspect", "verify", "guidance"] {
            assert!(!about(&[name]).contains("paid"), "{name}");
        }
        assert!(about(&["worktree", "take"]).contains("discarded"));
        assert!(about(&["worktree", "release"]).contains("discards them unrecoverably"));
        assert!(about(&["worktree", "prune"]).contains("whatever a released lease left"));
    }

    /// The claim: `--fix` and `--staged` are refused together while parsing, since `--fix`
    /// repairs the working tree and `--staged` judges the index.
    #[test]
    fn fix_and_staged_are_refused_together() {
        assert!(Cli::try_parse_from(["klarch", "check", "--staged"]).is_ok());
        assert!(Cli::try_parse_from(["klarch", "check", "--fix"]).is_ok());
        assert!(Cli::try_parse_from(["klarch", "check", "--fix", "--staged"]).is_err());
    }
}
