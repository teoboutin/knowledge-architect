//! The binary `klarch`: every command of the checker, with no extension registered, per
//! `design@cli@the-commands-are-a-library-module`.
//!
//! A project whose manifest declares only what the checker reads runs this. A project with a
//! subject of its own builds a binary that registers the extension for it.

use std::path::Path;
// Stderr is written with `writeln!`, its error ignored, per
// `design@knowledge-architect@output-nobody-reads`.
use std::io::Write as _;
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "klarch",
    version,
    about = "Explore project records and check their structure and references.",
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
                knowledge_architect_mutate::CRATE_DIR,
                knowledge_architect_mutate::PACKAGE,
            ),
            knowledge_architect_mutate::CRATE_DIR.into(),
        ),
        (
            library(
                knowledge_architect_methodology::CRATE_DIR,
                knowledge_architect_methodology::PACKAGE,
            ),
            knowledge_architect_methodology::component_dir(),
        ),
    ];
    let libraries: Vec<knowledge_architect::cli::Library> =
        linked.iter().map(|(library, _)| library.clone()).collect();
    let packages: Vec<&str> = libraries.iter().map(|library| library.package).collect();
    let dirs: Vec<&Path> = linked.iter().map(|(_, dir)| dir.as_path()).collect();
    let outcome = knowledge_architect::cli::Embedding {
        libraries: &libraries,
        packages: &packages,
        checker: &dirs,
    }
    .dispatch(cli.command, &mut []);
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

    /// The claim: `worktree`'s verbs are refused while parsing: `take` with no agent or with an agent outside the pool's words, `release` with
    /// both a take id and `--force`, with neither, with `--force` and no slot, or with a take id of
    /// another shape than `take` prints, and `prune` with no `--unused-for`. Mutation checked, in
    /// the declaration of `WorktreeReleaseArgs` of `path@cli@src/cli/worktree.rs`:
    /// `value_parser = parse_take_id` removed; caught.
    #[test]
    fn worktree_combinations_are_refused_while_parsing() {
        let parse = |args: &[&str]| Cli::try_parse_from([&["klarch", "worktree"], args].concat());
        assert!(parse(&["take", "--agent", "a", "--agent", "b", "--at", "HEAD"]).is_ok());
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

    /// The claim: the help of `worktree take`, `release` and `prune` names the discard of a
    /// slot's contents, per `design@worktree-pool@release-relinquishes-the-slot`.
    #[test]
    fn discarding_commands_warn_in_their_help() {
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
        assert!(about(&["worktree", "take"]).contains("discarded"));
        assert!(about(&["worktree", "release"]).contains("discards them unrecoverably"));
        assert!(about(&["worktree", "prune"]).contains("whatever a released lease left"));
    }

    /// Options that contradict each other are refused while parsing. Nothing after the parse looks
    /// again, so a declaration that lost its rule would silently ignore one of the two.
    #[test]
    fn contradicting_options_are_refused_while_parsing() {
        let accepted = |line: &str| {
            Cli::try_parse_from(std::iter::once("klarch").chain(line.split(' '))).is_ok()
        };
        for line in [
            "check --staged",
            "check --fix",
            "show x --without-supplement",
            "show x --tag warning --bodies",
            "transcript show s --from a --to b",
            "transcript show s --from-line 1 --to-line 2",
            "history move-commits a --after b",
            "history move-commits --onto b",
            "history squash-scattered --fixups",
            "history squash-scattered a b --anchor newest --message-file m",
            "history squash-scattered a b --keep-anchor-message",
        ] {
            assert!(accepted(line), "{line}");
        }
        for line in [
            "check --fix --staged",
            "show x --bodies",
            "show x --bodies --without-supplement",
            "show x --tag warning --without-supplement",
            "show x --tag alternative",
            "transcript show s --from a --from-line 1",
            "transcript show s --to b --to-line 2",
            "history reword a --message-for b f",
            "history move-commits a",
            "history move-commits --after b",
            "history move-commits --after b --onto c",
            "history move-commits a --onto c",
            "history move-commits a --after b --onto c",
            "history squash-scattered",
            "history squash-scattered a --fixups",
            "history squash-scattered --fixups --anchor newest",
            "history squash-scattered --fixups --message-file m",
            "history squash-scattered --fixups --keep-anchor-message",
            "history squash-scattered a b --message-file m --keep-anchor-message",
        ] {
            assert!(!accepted(line), "{line}");
        }
    }
}
