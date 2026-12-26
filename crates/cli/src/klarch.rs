//! The program `klarch` without its process: what it declares on the command line, and a run over a
//! given directory. `main` calls these two functions, and so does a test that starts no process, per
//! `design@testing@nested-cargo-builds-the-binary`.
//!
//! It is public because the program and those tests are outside this library. A project does not rely
//! on it. A program that registers an extension calls [`cli::Embedding::dispatch`].

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;

use crate::cli;

/// Where a newcomer starts, and what every command's exit code means.
const AFTER_HELP: &str = "\
Start with `check`, then `show register@goal` and `list issue`. Add --help to any command.

Exit codes: 0, the command ran. 1, it ran and the answer is negative, such as findings \
or a search without a result. 2, it could not run, or could not finish printing. The guide says more:
https://github.com/teoboutin/knowledge-architect/blob/main/crates/cli/README.md#exit-codes";

#[derive(Parser)]
#[command(
    name = "klarch",
    version,
    about = "Explore project records and check their structure and references.",
    arg_required_else_help = true,
    max_term_width = 100,
    after_help = AFTER_HELP
)]
struct Cli {
    #[command(subcommand)]
    command: cli::Command,
}

/// The command that `words` ask for. The first word is the name of the program, as in
/// [`std::env::args_os`].
///
/// # Errors
///
/// The words are no command of `klarch`, or ask for `--help` or `--version`. The error holds the text
/// to print and the exit code.
pub fn parse<W: Into<OsString> + Clone>(
    words: impl IntoIterator<Item = W>,
) -> Result<cli::Command, clap::Error> {
    Cli::try_parse_from(words).map(|cli| cli.command)
}

/// Run `command` as `klarch` does when it is started in `dir`.
///
/// `dir` decides which project the command acts on, and the directory given to `init` or
/// `new-component` starts there. The message file of a `history` command still starts at the working
/// directory of the process, so give an absolute path in a test. The result goes to the stdout of the process, which most commands end if nobody reads it.
///
/// # Errors
///
/// As for [`cli::Embedding::dispatch`].
pub fn run(command: cli::Command, dir: &Path) -> Result<ExitCode, String> {
    // Every library this program links needs a row here. Without it a build from another checkout is
    // not recognised by that library, per `design@check@a-foreign-build-is-refused`, and the strings in
    // its source are read as claims, per `design@check@checker-directories-are-compiled-in`. Tests of
    // `path@testing@tests/binary.rs` compare the rows with the dependencies of this crate. The first
    // row covers the program too, since it is in the same package.
    let library = |crate_dir: &str, package| cli::Library {
        crate_dir: std::path::PathBuf::from(crate_dir),
        package,
    };
    let linked = [
        (cli::this_library(), crate::component_dir()),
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
    let libraries: Vec<cli::Library> = linked.iter().map(|(library, _)| library.clone()).collect();
    let packages: Vec<&str> = libraries.iter().map(|library| library.package).collect();
    let dirs: Vec<&Path> = linked.iter().map(|(_, dir)| dir.as_path()).collect();
    cli::Embedding::new(&libraries, &packages, &dirs).dispatch_in(dir, command, &mut [])
}

#[cfg(test)]
mod tests {
    use super::*;

    // clap notices a mistake in a declaration, such as two options of one name, only when somebody
    // types that command. This looks at all of them.
    #[test]
    fn cli_declaration_is_consistent() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    /// clap has no rule between two values, so our own code refuses a `--to` that is not above
    /// `--from`. The caller should see no difference from an error of clap.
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

    /// Nothing after the parse looks again. A `release` with a take id and `--force` would ignore
    /// `--force`.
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
        assert!(parse(&["prune", "--slots-only", "--unused-for", "0", "--dry-run"]).is_ok());
        assert!(parse(&["prune", "--slots-only"]).is_err());
        assert!(parse(&["prune"]).is_err());
    }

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

    /// After the parse, a commit without its file or a file without its commit would be ignored.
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
        assert!(reword(&["--replace", "-x", "--apply", "a", "b"]).is_ok());
        assert!(reword(&["a", "--replace", "x", "y", "--replace", "p", ""]).is_ok());
        assert!(reword(&["a", "b", "--filter", "cat", "--apply"]).is_ok());
        assert!(reword(&["a", "--replace", "x"]).is_err());
        assert!(reword(&["--replace", "x", "y"]).is_err());
        assert!(reword(&["--filter", "cat"]).is_err());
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

    /// What a slot held cannot be brought back, so the help says that it goes, per
    /// `design@worktree-pool@release-relinquishes-the-slot`.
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
            "list",
            "list issue word --in x --kind defect",
            "show x --without-supplement",
            "show x --tag warning --bodies",
            "search a word --limit 3",
            "search --phrase a word",
            "search --change --base a --limit 3",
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
            "list --in x",
            "show x --bodies",
            "show x --bodies --without-supplement",
            "show x --tag warning --without-supplement",
            "show x --tag alternative",
            "search",
            "search --phrase",
            "search --change word",
            "search --change --phrase",
            "search --base a word",
            "search --base a --phrase word",
            "transcript show s --from a --from-line 1",
            "transcript show s --to b --to-line 2",
            "history reword a --message-for b f",
            "history reword a --replace x y --filter cat",
            "history reword a --replace x y --message-file f",
            "history reword a --filter cat --message-file f",
            "history reword --replace x y --message-for a f",
            "history reword --filter cat --message-for a f",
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
